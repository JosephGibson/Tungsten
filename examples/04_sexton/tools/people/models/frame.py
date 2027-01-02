"""A backbone of iron to carry the heat off: a yoke of pipe across the shoulders, a small drum at the loins, and between them on one pipe three broad fins like the bones of a
back, each with its spur, the last of them white with frost. Two ribbed hoses go from the yoke in at the nape."""
import exact
from hook import *
from lib_iron import *

#        a fin's middle height, half its width, how far its ends hang, half its thickness
FINS = ((29.30, 3.55, .95, .66), (26.85, 3.20, .90, .62), (24.60, 2.45, .75, .54))
TOP, LOW, YOKE = 32.0, 22.55, 4.75
OFF, DEEP = .85, 1.05                                                        # how far off the trunk they begin, and how far back a fin goes
RIME = ('#5d6d76', '#8fa3ad', '#c5d6dc', '#ffffff')                          # frost, before the metal's dye
made(fr_iron=M(METAL, .8, 4.2, .04, 1.4, gloss=.5), fr_drum=M(METAL, .9, 4.6, .03, 1.6, gloss=.8), fr_boss=M(METAL, 1.4, 5.0, .03, 1.6, gloss=.9), fr_rime=M(RIME, .4, 3.0, .10, 2.0),
     fr_hose=M(METAL, .0, 2.6, .02, 1.6, gloss=.5))
joined('fr_top', 'fr_flange', 'fr_cuff')
joined('fr_low', 'fr_hoop')
joined('fr_fin', 'fr_boss', 'fr_pipe')


def run(way):
    """How far down a way of straight runs a rest point is, in units."""
    P = np.array(way, float)
    S_ = np.concatenate([[0], exact.running(ln(np.diff(P, axis=0)))])

    def at(q):
        best, out = None, None
        for i, (a, b) in enumerate(zip(P, P[1:])):
            ab, w = b - a, q - a
            t = clamp((exact.by(w, ab)) / (exact.by(ab, ab)))
            d, s = ln(w - t[..., None] * ab), S_[i] + t * (S_[i + 1] - S_[i])
            best, out = (d, s) if best is None else (np.minimum(best, d), np.where(d < best, s, out))
        return out
    return at


@draws(Person, 'frame')
def frame(self):
    L = 'frame'
    q_ = lambda p: self.q('chest', p)
    back = lambda z, t, x=0.0: self.on_front(x, z, t, back=True)

    def fin(mid, half, drop, t):
        def dist(p):
            q, d = q_(p), self.trunk(p)
            x, y, z = np.abs(q[..., 0]), q[..., 1], q[..., 2]
            u = x / half
            deep = OFF + DEEP * np.sqrt(np.maximum(1 - .80 * u * u, .02))          # it narrows to its ends
            thick = t * (1 - .50 * u)
            return np.maximum(np.maximum(d - deep, OFF - .4 - d), np.maximum(np.maximum(np.abs(z - (mid - drop * exact.raised(u, 1.6))) - thick, x - half), y)) * .72
        return dist
    for z, half, drop, t in FINS:
        self.add(L, 'fr_fin', 'chest', fin(z, half, drop, t), 'fr_iron', ((0, -3.2, z - .3), 4.2), free=True)
        c = back(z, OFF + DEEP)
        self.add(L, 'fr_boss', 'chest', bar([plus(c, (0, .5, .22)), plus(c, (0, -1.05, -.62 if z > 25 else -.30))], [t + .10, .34]), 'fr_boss', (c, 1.9))
    a, b = back(TOP - .5, OFF + .60), back(24.6 if self.facing == 'e' else LOW + .4, OFF + .60)
    self.add(L, 'fr_pipe', 'chest', bar([a, back(28.0, OFF + .60), b], .50), 'fr_boss', (mix(a, b, .5), 5.4))
    # the yoke goes round with the shoulders, its ends a little up
    way = [back(TOP + .5 * exact.sq(x / YOKE), OFF + .80, x) for x in np.linspace(-YOKE, YOKE, 9)]
    self.add(L, 'fr_top', 'chest', bar(way, .88), 'fr_drum', (back(TOP, OFF + .8), YOKE + 1.4))
    for i, j in ((0, 1), (-1, -2)):
        w = np.array(way[i]) - np.array(way[j])
        w = w / exact.length(w)
        self.add(L, 'fr_flange', 'chest', sdf.cylinder(plus(way[i], tuple(w * -.55)), plus(way[i], tuple(w * .15)), 1.22, .05), 'fr_boss', (way[i], 1.7))
    c, side_on = back(LOW, OFF + .60), self.facing == 'e'                       # from the side the hip leaves of the small drum only a sliver
    if not side_on:
        self.add(L, 'fr_low', 'chest', sdf.cylinder(plus(c, (-1.75, 0, 0)), plus(c, (1.75, 0, 0)), .70, .16), 'fr_drum', (c, 2.7))
    for s in SIDES:
        m = plus(c, (1.35 * s, 0, 0))
        if not side_on:
            self.add(L, 'fr_hoop', 'chest', sdf.cylinder(plus(m, (-.24, 0, 0)), plus(m, (.24, 0, 0)), .88, .04), 'fr_boss', (m, 1.3))
        c0 = back(TOP + .12, OFF + .8, 2.7 * s)
        way = curve([plus(c0, (0, 0, .3)), plus(c0, (.30 * s, .10, 1.5)), plus(c0, (-.35 * s, .75, 2.55)), (.95 * s, -1.6, 34.9)], 7)
        self.add(L, 'fr_hose', 'chest', bar(way, .54), 'fr_hose', ((2.0 * s, -2.8, 33.9), 2.9))
        FIELD[self.parts[-1].name] = {'run': lambda p, f=run(way): f(q_(p))}
        self.add(L, 'fr_cuff', 'chest', bar([plus(c0, (0, 0, .5)), plus(c0, (.05 * s, 0, 1.05))], .70), 'fr_boss', (c0, 1.9))
    return self


@paints('fr_fin', 'fr_boss', 'fr_pipe', 'fr_top', 'fr_low', 'fr_hoop', 'fr_flange', 'fr_hose', 'fr_cuff')
def _(P):
    def form(x, y, z):
        v = np.stack([x, y, z], -1)
        return P.light_on('chest', v / np.maximum(ln(v), 1e-6)[..., None])
    one = np.ones(P.x.shape)
    f, d, h = P.on('fr_fin'), P.on('fr_top', 'fr_low'), P.on('fr_hoop', 'fr_cuff', 'fr_flange')
    # a fin is lit along its upper side, whatever its own light, and dark beside its spur
    i = np.argmin(np.stack([np.abs(P.z + .3 - m) for m, *_ in FINS]), 0)
    mid, half, drop, t = (np.array([v[k] for v in FINS])[i] for k in range(4))
    u = clamp(P.ax / half)
    v = (P.z - (mid - drop * exact.raised(u, 1.6))) / (t * (1 - .50 * u))
    P.place[f] = (.9 + 2.4 * form(P.x / 3.2, -one, .4 * one) + np.where(v > .15, 1.2, np.where(v < -.45, -.9, 0)) - np.where(P.ax < .85, 1.3, 0))[f]
    P.light(P.on('fr_boss'), .9)
    iron(P, d, edge=.6, rub=.4, soot=.2, rust=1)
    P.light(d, .5)
    P.light(h, 1.3)
    P.dark(P.on('fr_top') & (P.ax > YOKE - 1.0), 2.2)                            # the seam against its flange
    P.dark(P.on('fr_low') & (P.z < LOW - .1), .9)
    P.as_(P.on('fr_top') & (P.fbm(.8, 41) > .60) & (P.ax < 2.4), 'ir_rust')
    hose = P.on('fr_hose')
    P.dark(hose & (np.mod(P.field('run') / .98, 1) >= .62), 1.4)
    cold = (f & (P.z < FINS[2][0] + .7)) | (f & (P.z < FINS[1][0] + .1) & (P.fbm(.8, 3) > .52)) | (P.on('fr_low') & (P.fbm(.8, 7) > .45))
    P.as_(cold, 'fr_rime')


@ends('frame')
def _(E):
    tidy(E)
    no_lumps(E)
