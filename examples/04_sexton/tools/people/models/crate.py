"""A crate to carry, the yard's own made small: a planked lid with two riveted battens that overhangs it, iron at its corners, the parish's sign burnt in, a paper band over the lid and down the front under a lead seal, rope to lift it by."""
import exact
from lib_load import *
FOUL = ('#1a1311', '#291d18', '#3b2a22', '#5b3a2a')                                 # rust and filth, as the props have it
made(cr_wall=M(OAK, 2.7, 6.0, .02, 1.6), cr_lid=M(OAK, 2.0, 5.4, .02, 1.6), cr_batten=M(OAK, 2.8, 6.2, .02, 1.6), cr_iron=M(SOOT, 1.8, 5.2, .02, 1.3, gloss=.5), cr_rust=M(FOUL, .8, 3.4, .06, 1.3), cr_rope=M(HESSIAN, 1.0, 5.0, .05, 2.0),
     cr_paper=M(PAGE, 2.6, 5.4, .03, 1.6))
A, B, H, BAND = 4.6, 3.1, 2.75, 1.5                                                        # half its length, its depth, its height under the lid


@draws(Held, 'crate')
def crate(self):
    x, y, z = self.middle()
    o = self.load = Load(self, (x, y + 1.7, z + 1.75))
    o.part('cr_wall', lambda u, v, w: slab(u, v, w, A, B, H, .1), 'cr_wall', r=6.3)
    for i in SIDES:
        for j in SIDES:
            o.part('cr_iron', lambda u, v, w, i=i, j=j: slab(u - i * (A - .45), v - j * (B - .45), w, .6, .6, H + .05, .08), 'cr_iron', (i * (A - .45), j * (B - .45), 0), 3.0)
        o.part('cr_rope', lambda u, v, w, i=i: np.maximum(np.sqrt(exact.sq(np.sqrt(exact.sq(v) + exact.sq(w + .1)) - 1.3) + exact.sq(u - i * (A + .12))) - .34, w + .1), 'cr_rope', (i * (A + .1), 0, -.6), 1.9)

    def lid(u, v, w):
        d = slab(u, v, w - H - .25, A + .3, B + .35, .34, .08)
        bite = np.maximum(np.abs(v - 1.75) - .62, u + 4.35 - .25 * exact.sin(v * 9))                # one board is broken short
        return np.maximum(d, -bite)
    o.part('cr_lid', lid, 'cr_lid', (0, 0, H + .25), 6.4)
    for i in SIDES:
        o.part('cr_batten', lambda u, v, w, i=i: slab(u - i * 2.95, v, w - H - .78, .6, B + .3, .26, .08), 'cr_batten', (i * 2.95, 0, H + .8), 3.7)
    o.part('cr_paper', lambda u, v, w: np.minimum(slab(u - BAND, v, w - H - .62, .8, B + .42, .08, .03), slab(u - BAND, v - B - .4, w - H + .55, .8, .07, 1.2, .03)), 'cr_paper', (BAND, 0, H), 4.4)
    return self


def boards(P, m, along, across, wide, seed):
    """Boards side by side across `across`, the grain running `along`: each its own tone, a dark seam between two and the lower one's edge caught by the light."""
    k = np.floor(across / wide + seed * .37)
    P.shift += np.where(m, np.array((.0, .7, -.5, .35, -.2))[(k.astype(int) + seed) % 5], 0)
    g = P.noise(np.stack([along * .30, across * 3.1, k * 3], -1), 1.0, 31 + seed)
    P.light(m & (g > .80), 1.0)
    P.dark(m & (g < .19), 1.0)
    k = np.where(m, k, 99)
    up = lambda q: np.roll(q, 1, 0)
    cut = m & up(m) & (k != up(k))
    P.dark(cut, 2.6)
    P.light(m & up(cut), .9)


@paints('cr_wall')
def _(P):
    u, v, w, m = P.field('u'), P.field('v'), P.field('w'), P.on('cr_wall')
    end = np.abs(P.n[..., 0]) > .7
    for face, along in ((end, v), (~end, u)):
        boards(P, m & face, along, w, 1.84, 3)
    low = w < -H + .55 + .7 * P.noise(np.stack([u, v, w], -1), .8, 5)
    P.as_(m & low, 'cr_rust')                                                       # filth where it is set down
    P.dark(m & (w > H - .42), 1.6)                                                  # the lid's shadow


@paints('cr_lid')
def _(P):
    u, v, w, m = P.field('u'), P.field('v'), P.field('w'), P.on('cr_lid')
    boards(P, m & (P.n[..., 2] > .7), u, v, 2.3, 1)


@paints('cr_paper')
def _(P):
    v, w = P.field('v'), P.field('w')
    front = np.abs(P.n[..., 1]) > .7
    P.dark(~front & ((np.floor(v * 1.73 * 1.0) % 3) == 0), 1.6)                      # ruled lines
    P.dark(front & ((np.floor(w * 3) % 3) == 0), 1.6)


@paints('cr_iron')
def _(P):
    w = P.field('w')
    P.as_(P.on('cr_iron') & (w < -1.1 + 1.5 * P.noise(np.stack([P.field('u'), P.field('v'), w * .6], -1), .9, 9)), 'cr_rust')


NAIL = ('hm', 'md')
NAILS = dict(h=S6, m=S4, d=S1)
LEAD = {6: ('.aaab.', 'acccmb', 'acmmcm', 'acmmcm', 'bmcccd', '.bmmd.'), 5: ('.aab.', 'accmb', 'acmcm', 'bmccd', '.bmd.')}
LEADS = dict(a=S7, b=S6, m=S5, d=S4, c=S3)


@ends('crate')
def _(E):
    T, o = Lay(E), E.s.load
    near = lambda P, slack=.6: (lambda x, y: 0 <= int(y) < T.h and 0 <= int(x) < T.w and T.near[int(y), int(x)] < exact.by(P, TOWARD_) + slack)(*T.at(P))

    def on(P, rows, legend, rise=0.0, bias=(0, 0)):
        if near(P):
            slant(E, T.at(P) + bias, rows, legend, rise)
    turned = {'s': 0, 'se': 1, 'e': 0, 'ne': 1, 'n': 0}[E.facing]
    seen = lambda *n: float(exact.by(o.way(*n), TOWARD_))
    if seen(0, 1, 0) > .3:                                                          # the front
        rise = -.5 if turned else 0
        on(o.at(-1.15, B, -.15), BURNT[9 if turned else 11], SOOTED, rise)
        on(o.at(BAND, B + .4, .9), LEAD[5 if turned else 6], LEADS, 0)
    if seen(1, 0, 0) > .3:                                                          # the end
        rise = 0 if not turned else .5 if E.facing == 'se' else -.5
        on(o.at(A, 0, .9), BURNT[7], SOOTED, rise)
    for i in SIDES:                                                                 # rivets: on the battens, and down the irons
        for v in (-B + .5, B - .3):
            on(o.at(i * 2.95, v, H + 1.04), NAIL, NAILS)
        for w in (-1.9, .2, 1.7):
            if seen(0, 1, 0) > .3:
                on(o.at(i * (A - .4), B + .15, w), NAIL, NAILS)
            if seen(1, 0, 0) > .3:
                on(o.at(A + .15, i * (B - .4), w), NAIL, NAILS)
