"""A clerk's hand, or a thief's, and the finest work in the parish: brass over black steel. A machined cup at the elbow, a piston on one side and a rod on the other,
and between them a glass channel with its wires and one lit thread; a yoke, a lit ring where the wrist turns, a plate with a bead of dark glass at every knuckle, and five long
jointed fingers. What is lit is little, and in the green of every other instrument. It stands across the eye from whatever side one looks, so that its channel is seen and its fingers can be counted. Its colours are its own: no
metal's dye reaches it, for a dye would make its steel and its glass brass."""
import exact
from hook import *
from lib_arms import *
from lib_arms2 import *
adds('arm', 'quick', metal=False)

BR, ST = look.GILT, look.SOOT
GREEN = look.PHOS                                                              # the instruments' green: the lit eye's, and the further hands' lamp
WIRE = ('#3a0f0a', '#7a2418', '#a8452e')
made(qk_brass=M(BR, 2.6, 5.6, .03, 1.5, gloss=1.2), qk_steel=M(ST, 1.7, 4.4, .03, 1.5, gloss=1.0), qk_bright=M(('#3a383e', '#68646a', '#9b9698', '#cdc8c4', '#f0ebe2'), 1.4, 3.6, .02, 1.5, gloss=1.0), qk_low=M(GREEN, 4, 4, glow=True), qk_lit=M(GREEN, 5, 5, glow=True), qk_high=M(GREEN, 6, 6, glow=True),
     qk_glass=M(GREEN[:4], .4, 2.4, .0, 1.0, gloss=1.0), qk_wire=M(WIRE, .8, 2.0, .0, 1.0))

APART, YOKE = 1.22, .84                                                        # the piston and the rod from the middle; the yoke, down the forearm
# each finger: (down from the wrist, across) at its knuckle, its two joints and its tip; the thumb first
FINGERS = (((.70, -.85), (1.25, -1.90), (2.05, -2.55), (2.95, -2.75)),
           ((1.45, -.95), (2.75, -1.55), (3.95, -1.82), (5.05, -1.72)), ((1.60, -.33), (3.10, -.60), (4.50, -.70), (5.85, -.58)),
           ((1.60, .33), (3.10, .48), (4.45, .58), (5.70, .62)), ((1.45, .95), (2.60, 1.52), (3.65, 1.86), (4.65, 1.98)))
# and shut on what they hold: the same, each with how far it stands toward one
SHUT = (((.70, -.85, .1), (1.30, -1.55, .5), (2.00, -1.45, .8), (2.45, -.85, .9)),
        ((1.45, -.98, .1), (2.35, -1.08, .5), (2.75, -1.06, .4), (2.60, -1.04, -.2)), ((1.55, -.34, .1), (2.55, -.38, .6), (3.00, -.38, .4), (2.85, -.36, -.2)),
        ((1.55, .34, .1), (2.50, .36, .6), (2.95, .36, .4), (2.80, .36, -.2)), ((1.45, .98, .1), (2.25, 1.04, .5), (2.65, 1.02, .4), (2.50, 1.0, -.2)))
clamp_ = lambda v: min(max(v, 0.0), 1.0)


@draws(Person, 'arm_quick')
def arm_quick(self, s, cuffed):
    L, b = 'limb', f'fore{s}'
    e, w = ELBOW[s], WRIST[s]
    d = np.array(hung(self, s))
    want = (-.5 * s, 1.0, .4)
    c = -np.array(shown_side(self, s, tuple(d), want))
    n = np.cross(d, c)
    look_ = exact.by(np.array(self.b.seg[b].m).T, np.array(sdf.TOWARD))
    if exact.by(n, look_) < 0:
        n = -n
    fwd = before(self, s)
    root = np.array(plus(w, fwd))
    at = lambda a, x=0.0, h=0.0: tuple(float(k) for k in root + d * a + c * x + n * h)
    # the forearm's own line, from the elbow to the yoke
    c0 = -np.array(shown_side(self, s, DOWN_ARM, want))
    e0, e1 = np.array(e, float), np.array(plus(mix(e, w, YOKE), fwd))
    long_ = float(exact.length(e1 - e0))
    d0 = (e1 - e0) / long_
    n0 = np.cross(d0, c0)
    if exact.by(n0, look_) < 0:
        n0 = -n0
    n0 = n0 / exact.length(n0)
    k_ = long_ / (YOKE * FORE)                                                 # the line is longer where the hand is brought before a skirt
    fore = lambda t, x=0.0, h=0.0: tuple(float(k) for k in e0 + d0 * (t * k_) + c0 * x + n0 * h)

    def own(q):
        r = q - root
        return exact.by(r, d), exact.by(r, c), exact.by(r, n)

    def down_(q):
        r = q - e0
        return exact.by(r, d0) / k_, exact.by(r, c0), exact.by(r, n0)
    hand = {k: (lambda p, i=i: own(self.q(b, p))[i]) for i, k in enumerate('axh')}
    arm = {k: (lambda p, i=i: down_(self.q(b, p))[i]) for i, k in enumerate('axh')}

    def put(name, fn, mat, c_, r, tell=hand, **more):
        self.add(L, name, b, fn, mat, (c_, r))
        FIELD[self.parts[-1].name] = {**tell, **more}
    Y = YOKE * FORE
    if not cuffed:
        def cup(q):
            t, x, h = down_(q)
            r = exact.interp(t, [-.5, .35, .9, 1.25], [1.15, 1.42, 1.50, 1.34])
            return np.maximum(section(x, h, r, r), np.maximum(-.55 - t, t - 1.25)) * .85
        put('qk_cup', cup, 'qk_steel', fore(.35), 2.0, arm)
        put('qk_rim', lambda q: (lambda t, x, h: np.maximum(section(x, h, 1.62, 1.60), np.abs(t - 1.22) - .19) * .9)(*down_(q)), 'qk_brass', fore(1.22), 1.9, arm)
        put('qk_piston', sdf.capsule(fore(1.5, -APART), fore(2.95, -APART), .43), 'qk_brass', fore(2.2, -APART), 1.4, arm)
        put('qk_ram', sdf.capsule(fore(2.95, -APART), fore(Y, -APART), .24), 'qk_bright', fore(3.9, -APART), 1.4, arm)
        put('qk_rod', sdf.capsule(fore(1.3, APART), fore(Y, APART), .27), 'qk_bright', fore(3.0, APART), 2.2, arm)
        put('qk_clip', sdf.capsule(fore(2.9, APART), fore(3.35, APART), .42), 'qk_brass', fore(3.1, APART), .8, arm)
        put('qk_glass', sdf.capsule(fore(1.3), fore(Y - .1), .54), 'qk_glass', fore(3.0), 2.4, arm)
        put('qk_yoke', lambda q: (lambda t, x, h: np.maximum(np.maximum(np.abs(x) - 1.55, np.abs(h) - .62), np.abs(t - Y) - .32) * .9)(*down_(q)), 'qk_steel', fore(Y), 1.8, arm)
    # where the wrist turns: a black hub, a lit ring round it, a brass one under that
    a0 = -.95 if not cuffed else -1.3

    def drum(r, lo, hi):
        return lambda q: (lambda a, x, h: np.maximum(exact.hypot(x, h) - r, np.maximum(lo - a, a - hi)) * .9)(*own(q))
    put('qk_hub', drum(.66, a0, .9), 'qk_steel', at(0), 1.5)
    if cuffed:
        put('qk_brow', drum(1.10, a0, -.42), 'qk_brass', at(-.85), 1.4)
    put('qk_ring', drum(1.02, -.34, -.02), 'qk_lit', at(-.2), 1.2)
    put('qk_band', drum(1.06, .02, .42), 'qk_brass', at(.2), 1.3)

    def palm(q):
        a, x, h = own(q)
        return np.maximum(np.maximum(np.abs(x) - exact.interp(a, [.4, 1.3], [.72, 1.18]), np.abs(h) - .34), np.maximum(.4 - a, a - 1.55)) * .85
    put('qk_palm', palm, 'qk_steel', at(1.05), 1.6)
    open_ = self.b.pose.free
    for k, j, m, t in FINGERS if open_ else SHUT:
        k, j, m, t = [at(*v) if len(v) > 2 else at(*v, h) for v, h in zip((k, j, m, t), (.05, .30, .26, 0))]
        put('qk_bone', bent([k, j, m], [.27, .23, .21]), 'qk_brass', mix(k, m, .5), 1.7)
        put('qk_tip', bent([m, t], [.21, .10]), 'qk_bright', mix(m, t, .5), 1.1)
        put('qk_joint', sdf.sphere(plus(j, tuple(n * .06)), .27), 'qk_steel', j, .4)
    KNUCKLES[self.facing, s] = [at(k[0] - .10, k[1], .40) for k, *_ in (FINGERS if open_ else SHUT)[1:]]
    return self


KNUCKLES = {}
joined('qk_bone', 'qk_tip', 'qk_joint', 'qk_palm')
joined('qk_ring', 'qk_band', 'qk_brow')
joined('qk_piston', 'qk_ram')
joined('qk_rod', 'qk_clip')
joined('qk_cup', 'qk_rim')


@paints('qk_cup', 'qk_rim', 'qk_piston', 'qk_ram', 'qk_rod', 'qk_clip', 'qk_glass', 'qk_yoke', 'qk_hub', 'qk_ring', 'qk_band', 'qk_brow', 'qk_palm', 'qk_bone', 'qk_tip', 'qk_joint')
def _(P):
    cup, rim, pis, glass, yoke, palm, band, tip = (P.on('qk_' + n) for n in ('cup', 'rim', 'piston', 'glass', 'yoke', 'palm', 'band', 'tip'))
    a, x, h = P.field('a'), P.field('x'), P.field('h')
    for on in (cup, yoke, palm):
        any_, lit_ = MK.rims(P.frame.part, on)
        P.light(lit_, 1.5)
    P.dark(cup & (np.abs(a - .40) < .17), 1.6)                                  # a groove turned round the cup
    P.dark(pis & (np.abs(a - 2.55) < .17), 2.0)                                 # the gland of the piston
    # the channel: glass at its edges, a wire down one side of it, a lit thread down the other
    P.as_(glass & (x > .14), 'qk_wire')
    P.light(glass & (x > .14) & (np.mod(a, 1.3) < .45), 1.0)
    thread = glass & (np.abs(x + .10) < .16)
    thread &= (a > 1.75) & (a < YOKE * FORE - .75)
    P.as_(thread, 'qk_low')                                                     # low, and a bright beat or two along it
    P.as_(thread & (np.mod(a, 1.5) < .4), 'qk_high')
    ring = P.on('qk_ring')                                                      # the ring is black steel, with a lit pane where one looks at it
    rim_ = ring & (np.abs(x) < .60)
    P.as_(ring & ~rim_, 'qk_steel')
    P.as_(rim_ & (np.abs(x + .25) < .2), 'qk_high')
    P.as_(palm & (a < .72), 'qk_brass')                                         # the brass lip of the plate


@ends('arm_quick_r', 'arm_quick_l', 'hand_quick_r', 'hand_quick_l')
def _(E):
    tidy(E)
    s = 1 if E.piece.endswith('_r') else -1
    on = where_is(E, 'qk_palm', 'qk_bone')
    for p in KNUCKLES.get((E.facing, s), ()):                                   # at each knuckle a bead of dark glass, one texel of it lit
        x, y = E.texel(f'fore{s}', p)
        x, y = int(np.floor(x)), int(np.floor(y))
        if 0 <= y < on.shape[0] and 0 <= x < on.shape[1] and on[y, x]:
            E.stamp((x, y), ('l', 'k'), {'l': GREEN[6], 'k': GREEN[1]}, middle=(0, 0), on=on)
            E.glow[y, x] = True
    for part, a_, x_ in (('qk_yoke', YOKE * FORE, -1.22), ('qk_yoke', YOKE * FORE, 1.22)):      # a screw at either end of the yoke
        f = E.find(part, a=(a_, 1.0), x=(x_, 1.0), h=(.6, .3))
        if f and f[1] > .4:
            E.stamp(f[0], ('l',), {'l': BR[5]}, on=where_is(E, part))
