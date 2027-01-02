"""A forearm that is a gun: a square slab-sided receiver from the elbow down, a rail with two sights along its back, a fat barrel in a wider holed brake where the
hand was, and a box magazine standing out below it. It is turned in its socket so that whoever looks sees its flat, its port and its magazine from every side, and
carried a little ahead, so that its bore is seen. A strap about the upper arm takes the kick. It is a weapon and keeps a weapon's colours: no metal's dye reaches it."""
import exact
from hook import *
from lib_arms import *
from lib_arms2 import *
adds('arm', 'breech', metal=False)

SOOT_ = look.SOOT
made(br_slab=M(SOOT_, 1.2, 4.9, .04, 1.5, gloss=.6), br_black=M(SOOT_, .8, 3.6, .05, 1.5, gloss=.5), br_box=M(SOOT_, 2.8, 6.4, .05, 1.5, gloss=.8), br_worn=M(SOOT_, 4.2, 7.0, .03, 1.5, gloss=1.0),
     br_shell=M(look.GILT, 3.0, 5.6, .0, 1.5, gloss=1.2), br_rust=M(('#21130e', '#3d2118', '#5a3122', '#75432e'), 1.0, 2.6, .0, 1.4), br_hide=M(look.LEATHER, 1.0, 3.8, .07, 1.3, gloss=.15))
LONG_ = 10.2                                                                  # from the elbow to the muzzle: as long as a hand
CUFF = .80 * FORE                                                             # where it turns in a coat's sleeve
LOOKS = {'s': .56, 'se': .54, 'e': -.34, 'ne': -.58, 'n': -.60}               # how far it looks toward one, by the side it is seen from
TOP, FOOT, SIDE = -1.50, 1.45, 1.20                                           # the receiver, across it and through it
MAG, DEEP = (2.05, 3.60), 4.75                                                # the magazine along the gun, and how far out it stands
SLEEVED = 2.95                                                                # how much farther on the magazine sits, where a coat hides the rest


def slab(a, x, h, a0, a1, x0, x1, half, cut_=.0):
    """A square block along the gun, its long edges cut."""
    m, w = (x0 + x1) / 2, (x1 - x0) / 2
    d = np.maximum(np.abs(x - m) - w, np.abs(h) - half)
    if cut_:
        d = np.maximum(d, (np.abs(x - m) - w + np.abs(h) - half + cut_) * .7071)
    return np.maximum(d, np.maximum(a0 - a, a - a1))


@draws(Person, 'arm_breech')
def arm_breech(self, s, cuffed):
    L, b = 'limb', f'fore{s}'
    g = np.array(aimed(self, s, LOOKS[self.facing], .3, .75 if cuffed else 2.0))
    a0 = CUFF if cuffed else 0.0
    root = np.array(plus(mix(ELBOW[s], WRIST[s], a0 / FORE), before(self, s)))
    c = np.array(shown_side(self, s, tuple(g), (1.0 * s, -.7, -.75)))
    n = np.cross(g, c)
    look_ = exact.by(np.array(self.b.seg[b].m).T, np.array(sdf.TOWARD))
    if exact.by(n, look_) < 0:
        n = -n
    at = lambda a, x=0.0, h=0.0: tuple(float(k) for k in root + g * (a - a0) + c * x + n * h)

    def own(q):
        r = q - root
        return exact.by(r, g) + a0, exact.by(r, c), exact.by(r, n)
    tell = {k: (lambda p, i=i: own(self.q(b, p))[i]) for i, k in enumerate('axh')}

    def put(name, fn, mat, c_, r):
        self.add(L, name, b, lambda q: fn(*own(q)), mat, (c_, r))
        FIELD[self.parts[-1].name] = tell
    more = SLEEVED if cuffed else 0.0
    m0, m1 = MAG[0] + more, MAG[1] + more
    front, end = (7.0, LONG_ + .7) if cuffed else (5.25, LONG_)
    back = CUFF - .3 if cuffed else -.55

    def body(a, x, h):
        d = slab(a, x, h, back, front, TOP, FOOT, SIDE, .42)
        return np.maximum(d, (x - a * .9 - 1.35) * .74) * .95                 # its heel cut off, where the elbow bends
    put('br_body', body, 'br_slab', at((back + front) / 2), (front - back) / 2 + 2.1)
    put('br_well', lambda a, x, h: slab(a, x, h, m0 - .30, m1 + .30, .6, FOOT + .55, SIDE + .16, .2), 'br_slab', at((m0 + m1) / 2, 1.2), 2.0)

    def mag(a, x, h):
        return np.maximum(slab(a, x, h, m0, m1, .8, DEEP, .92, .3), np.maximum(-9.0, x - DEEP - .1)) * .85
    put('br_mag', mag, 'br_box', at((m0 + m1) / 2, (FOOT + DEEP) / 2), 2.8)
    put('br_plate', lambda a, x, h: slab(a, x, h, m0 - .24, m1 + .24, DEEP - .25, DEEP + .30, 1.12) * .9, 'br_slab', at((m0 + m1) / 2, DEEP), 1.7)
    # the rail and its two sights
    r0 = CUFF if cuffed else .7
    put('br_rail', lambda a, x, h: slab(a, x, h, r0, front + .1, TOP - .52, TOP + .1, .62), 'br_worn', at((r0 + front) / 2, TOP - .2), (front - r0) / 2 + .8)
    put('br_sight', lambda a, x, h: slab(a, x, h, front - .75, front + .05, TOP - 1.35, TOP, .42), 'br_slab', at(front - .4, TOP - .7), 1.1)
    if not cuffed:
        put('br_sight', lambda a, x, h: slab(a, x, h, .75, 1.75, TOP - 1.10, TOP, .60), 'br_slab', at(1.25, TOP - .5), 1.1)
    # the barrel, and the brake it ends in
    t1 = end - 2.45
    put('br_tube', lambda a, x, h: np.maximum(exact.hypot(x, h) - 1.22, np.maximum(front - .4 - a, a - t1 - .3)), 'br_black', at((front + t1) / 2), 2.2)
    bore = sdf.cone(at(end - 1.4), at(end + .05), .95, 1.28)
    brake = lambda a, x, h: slab(a, x, h, t1, end, -1.82, 1.82, 1.55, .70) * .95
    self.add(L, 'br_brake', b, sdf.without(lambda q: brake(*own(q)), bore), 'br_slab', (at((t1 + end) / 2), 3.0))
    FIELD[self.parts[-1].name] = tell
    self.add(L, 'br_bore', b, sdf.cylinder(at(end - 1.2), at(end - .42), 1.36), 'ink', (at(end - .85), 1.6))
    if cuffed:
        return self

    # a leather cuff it is laced to the stump by, a strap about the upper arm, and a strut between them that takes the kick
    put('br_cuff', lambda a, x, h: slab(a, x, h, -.75, .10, TOP - .02, FOOT + .02, SIDE + .16, .5) * .9, 'br_hide', at(-.1), 2.3)

    def strap(p):
        k = self.along(s, p)
        return np.maximum(self.arm(s, p) - .90, (np.abs(k - .62) - .095) * 5.9) * .8
    self.add(L, 'br_strap', f'up{s}', strap, 'br_hide', (mix(SHOULDER[s], ELBOW[s], .62), 2.9), free=True)
    e, m = ELBOW[s], mix(SHOULDER[s], ELBOW[s], .62)
    stay = [plus(e, (1.55 * s, 0, -.6)), plus(e, (1.80 * s, 0, .6)), plus(m, (2.12 * s, 0, .1))]
    self.add(L, 'br_stay', f'up{s}', bent(stay, [.55, .48, .40]), 'br_worn', (plus(mix(e, m, .5), (1.9 * s, 0, .1)), 2.7))
    return self


joined('br_body', 'br_well')


@paints('br_body', 'br_well', 'br_mag', 'br_plate', 'br_rail', 'br_sight', 'br_tube', 'br_brake', 'br_strap', 'br_stay', 'br_cuff')
def _(P):
    k, w, m, q, r, i, t, e, l, y_, c = (P.on('br_' + n) for n in ('body', 'well', 'mag', 'plate', 'rail', 'sight', 'tube', 'brake', 'strap', 'stay', 'cuff'))
    a, x, h = P.field('a'), P.field('x'), P.field('h')
    end = float(a[e].max()) if e.any() else LONG_
    more = SLEEVED if end > LONG_ + .3 else 0.0
    for on, up_ in ((k | w, 1.6), (q | i, 1.4), (m, .8), (e, 1.5)):             # black, and worn to bright steel along every edge that is touched
        any_, lit_ = MK.rims(P.frame.part, on)
        P.light(lit_, up_)
        P.dark(any_ & ~lit_, .5)
    P.shift += np.where(k | w | m | e, (P.fbm(.7, 9) - .5) * .3, 0)
    P.dark(r & (np.mod(a, .95) < .42), 3.6)                                     # the rail's teeth
    P.dark(k & (np.abs(x - TOP - .55) < .16) & (h > .3), 1.4)                    # the lid of the receiver, and the seam under it
    P.light(w & (np.abs(x - .75) < .16), 1.2)                                    # the well's lip
    # the port in its side, and the brass in it
    port = k & (a > 1.0) & (a < 3.1) & (np.abs(x + .22) < .52) & (h > .4)
    P.as_(port, 'ink')
    P.as_(port & (a > 1.32) & (a < 2.75) & (np.abs(x + .16) < .34), 'br_shell')
    P.light(port & (a > 2.2), .8)
    # what it holds is counted through three holes in the magazine
    along = a - (MAG[0] + MAG[1]) / 2 - more
    for j in range(3):
        P.as_(m & (np.abs(x - 2.45 - .92 * j) < .24) & (np.abs(along) < .45) & (h > .4), 'br_shell')
    # the brake: two holes through it, black from the fire at the mouth
    for c_ in (end - 1.75, end - .95):
        P.as_(e & (np.abs(a - c_) < .24) & (np.abs(x) < 1.12) & (h > .3), 'ink')
    P.light(e & (a > end - .16), 2.6)
    # rust where water stands: under the well, at the brake's root, under the lid
    P.as_(k & (P.fbm(.8, 33) > .62) & (a > 3.4 + more) & (np.abs(x) < .5), 'br_rust')
    P.as_(e & (a < end - 2.1) & (P.fbm(.8, 7) > .45), 'br_rust')
    P.as_((m | q) & (x > DEEP - .55) & (P.fbm(.8, 12) > .62), 'br_rust')
    P.shift += np.where(l | c, (P.fbm(.8, 5) - .5) * 1.2, 0)


@ends('hand_breech_r', 'hand_breech_l')
def _(E):
    tidy(E)


@ends('arm_breech_r', 'arm_breech_l')
def _(E):
    tidy(E)
    s = 1 if E.piece.endswith('_r') else -1
    # the bolt's knob behind the port
    on = where_is(E, 'br_body', 'br_well')
    f = E.find('br_body', a=(.72, 1.0), x=(-.2, 1.0), h=(SIDE, .3))
    if f and f[1] > .4:
        E.stamp(f[0], ('ls', 'sk'), {'l': SOOT_[7], 's': SOOT_[5], 'k': SOOT_[0]}, on=on)
    at = mix(SHOULDER[s], ELBOW[s], .62)                                       # the strap's buckle
    for a in (65, -50):
        n = (math.cos(math.radians(a)) * s, math.sin(math.radians(a)), 0.0)
        if E.seen(f'up{s}', n) > .5:
            E.stamp(E.texel(f'up{s}', plus(at, times(n, 2.2))), ('lll', 'l.k', 'lll'), {'l': SOOT_[7], 'k': look.LEATHER[0]}, on=where_is(E, 'br_strap'))
            break
