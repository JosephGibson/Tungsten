"""Ribs of flat iron worn over the clothes: a breastbone of plate with three pairs of ribs bolted to it and bent round whoever wears them, and
a second plate behind that their other ends meet at. Under the lowest hang a page and, on the other side, a lead seal on a wire."""
import exact
from hook import *
from lib_legs import *
adds('chest', 'plated_ribs')
OFF, THICK = 1.05, .20                                                       # how far off the trunk they lie, half how thick they are
#        at the breast, how far they have dropped at the side, at the plate behind: heights on the lean man; and how far out they reach
RIBS = ((31.55, 1.1, 31.5, 3.45), (28.75, 1.1, 28.8, 3.95), (25.95, 1.0, 26.2, 3.75))
FLANK = (1.15, -1.75)                                                        # an arm hangs between: the ribs in front end before it, those behind begin after
BONE_ = ((24.1, 25.5, 31.1, 31.8, 33.0), (.10, .72, .72, 1.10, .92))         # the breastbone, from its point up: how high, half how wide
SPINE = ((25.2, 32.4), (.72, .72))
LEAF, PAPER = (1.95, 1.05, 22.2, 25.6), ('#4a3f2a', '#6d6045', '#94866a', '#b9ac8d', '#d8ccae')       # the page: its middle, half its width, its foot and its head
SEAL_AT, SEAL_R = (-1.85, 23.75), .92                                        # the seal's middle, half as wide as it is
LINES = [1.5]                                                                # how many to a unit
made(pr_paper=M(PAPER, 1.9, 4.4, .04, 1.4))


@draws(Person, 'plated_ribs')
def plated_ribs(self):
    L = 'plated_ribs'
    LINES[:] = [.75 if self.b.pose.lean < -1 else 1.5]                       # on someone lying the page is seen aslant: fewer lines of writing, each wider
    q_ = lambda p: self.q('chest', p)
    self.add(L, 'pr_skin', 'chest', lambda p: np.maximum(self.trunk(p) - .80, 20.5 - q_(p)[..., 2]) * .9, 'dark', ((0, 0, 28.0), 9.6), free=True)

    fore, aft = FLANK[0], FLANK[1] - (.5 if self.facing == 'e' else 0)        # seen from the side a sleeve swings back over them, and is drawn before they are

    def rib(mid, drop, far, front):
        def dist(p):
            q = q_(p)
            x, y, z = np.abs(q[..., 0]), q[..., 1], q[..., 2]
            u = x / far
            h = .46 * np.sqrt(np.maximum(1 - exact.sq(np.maximum(u - .72, 0) / .28), 1e-4))              # its end is round
            d = np.maximum(np.abs(self.trunk(p) - OFF) - THICK, np.abs(z - (mid - drop * u * u)) - h)
            return np.maximum(np.maximum(d, x - far), fore - y if front else y - aft) * .8
        return dist
    for front, drop, back, far in RIBS:
        self.add(L, 'pr_rib', 'chest', rib(front, drop, far, True), 'lg_shell', ((0, 1.6, front - .5), 5.8), free=True)
        self.add(L, 'pr_back', 'chest', rib(back, drop, far, False), 'lg_shell', ((0, -1.8, back - .5), 5.8), free=True)

    def plate(form, side):
        zs, half = form

        def dist(p):
            q, d = q_(p), self.trunk(p)
            x, y, z = np.abs(q[..., 0]), q[..., 1] * side, q[..., 2]
            w = exact.interp(z, zs, half)
            return np.maximum(np.maximum(d - (OFF + THICK + .36 - .26 * x / .72), .7 - d), np.maximum(np.maximum(x - w, .4 - y), np.maximum(zs[0] - z, z - zs[-1]))) * .8
        return dist
    self.add(L, 'pr_plate', 'chest', plate(BONE_, 1), 'lg_iron', ((0, 2.9, 28.5), 5.6), free=True)
    self.add(L, 'pr_spine', 'chest', plate(SPINE, -1), 'lg_iron', ((0, -2.9, 28.8), 5.0), free=True)
    x0, w, z0, z1 = LEAF

    def leaf_(p):
        q = q_(p)
        x, z = q[..., 0] - x0, q[..., 2]
        torn = z0 + .30 * exact.sin(5.1 * x + .6) + .22 * exact.sin(11.3 * x)
        return np.maximum(np.maximum(np.abs(self.trunk(p) - .90) - .08, np.abs(x) - w), np.maximum(np.maximum(torn - z, z - z1), -q[..., 1])) * .8
    self.add(L, 'pr_leaf', 'chest', leaf_, 'pr_paper', ((x0, 2.8, (z0 + z1) / 2), 3.4), free=True)
    x, z = SEAL_AT
    c = self.seal = self.on_front(x, z, OFF + .15)
    self.add(L, 'pr_seal', 'chest', sdf.cylinder(plus(c, (0, -.14, 0)), plus(c, (0, .14, 0)), SEAL_R, .05), 'lg_lead', (c, 1.2))
    top = self.on_front(x, RIBS[2][0] - .6, OFF)
    self.add(L, 'pr_wire', 'chest', sdf.capsule(top, plus(c, (0, 0, SEAL_R - .1)), .10), 'lg_iron', (mix(top, c, .5), 1.6))
    return self


@paints('pr_rib', 'pr_back', 'pr_plate', 'pr_spine', 'pr_leaf')
def _(P):
    rib, plate, leaf_ = P.on('pr_rib', 'pr_back'), P.on('pr_plate', 'pr_spine'), P.on('pr_leaf')
    worn(P, rib, edge=.5, rub=1.0, soot=.6, grain=.3, patch=.8)
    worn(P, plate, edge=.8, rub=.9, soot=.6, grain=.3, patch=.8)
    P.light(plate & (P.ax < .15), 1.0)
    P.as_((rib & (P.ax < 1.5) & (P.fbm(.8, 17) > .58)) | (rib & (P.ax > 2.9) & (P.fbm(.7, 5) > .62)) | (plate & (P.ax > .3) & (P.fbm(.7, 31) > .62)), 'lg_rust')
    row = np.floor(P.z * LINES[0])
    words = P.noise(np.stack([P.x * 2.6, row * 3.1, row * 0], -1), 1.6, 7) > .36
    P.dark(leaf_ & (np.mod(P.z * LINES[0], 1) < .5) & words & (np.abs(P.x - LEAF[0]) < .78) & (P.z < 24.9), 2.0)


SEAL = {6: ('.aaab.', 'acccmb', 'acmmcm', 'acmmcm', 'bmcccd', '.bmmd.'), 5: ('.aab.', 'acccm', 'acmcm', 'bcccd', '.mmd.'), 4: ('.ab.', 'accm', 'accd', '.md.')}      # lead, stamped with a ring
LEAD = {'a': SOOT[7], 'b': SOOT[6], 'm': SOOT[5], 'd': SOOT[4], 'c': SOOT[3]}
BOLT = ('.kk.', 'khmk', 'kmdk', '.kk.')
STEEL = {'k': SOOT[1], 'h': SOOT[7], 'm': SOOT[6], 'd': SOOT[4]}
MAKER = ('aaaa', 'akkb', 'bbbb')
BRASSY = {'a': BRASS[4], 'b': BRASS[3], 'k': BRASS[0]}


FRONT, BEHIND = ('pr_rib', 'pr_plate', 'pr_leaf', 'pr_seal', 'pr_wire'), ('pr_back', 'pr_spine')


@ends('plated_ribs')
def _(E):
    """The body under them is taken away again, each piece of iron takes an ink of its own, and then what is stamped."""
    names = np.array([n.split('#')[0] for n in E.frame.names] + [''])[E.frame.part]
    shown = FRONT if E.name == 'lying' or E.facing in ('s', 'se') else BEHIND if E.facing in ('ne', 'n') else FRONT + BEHIND      # no odd end of a rib from the other side
    alone(E, E.frame.hit & np.isin(names, shown))
    tidy(E)
    s, face = E.s, OFF + THICK + .3
    for side, part, iron in ((1, 'pr_plate', FRONT[:2]), (-1, 'pr_spine', BEHIND)):
        k = E.seen('chest', (0, side, .1))
        if k < .35 or part not in shown:
            continue
        for r in RIBS:
            E.stamp(E.texel('chest', s.on_front(0, r[0] if side > 0 else r[2], face, back=side < 0)), BOLT, STEEL, on=np.isin(names, iron))
        if side < 0:
            E.stamp(E.texel('chest', s.on_front(0, (RIBS[0][2] + RIBS[1][2]) / 2, face, back=True)), MAKER, BRASSY, on=names == part)
        else:
            E.stamp(E.texel('chest', plus(s.seal, (0, .14, 0))), SEAL[6 if k > .7 else 5 if k > .5 else 4], LEAD, on=names == 'pr_seal')
            x, y = E.texel('chest', s.on_front(LEAF[0] + .50, 24.25, .98))    # the red letter it begins with
            E.stamp((x, y), ('rr', 'rr'), {'r': '#8a2a24'}, on=names == 'pr_leaf')


def alone(E, on):
    """Nothing left but the texels `on`: one of ink round them, two on the shadow side, wherever the body does not stand before it."""
    near = np.where(E.frame.hit, exact.by(E.frame.point, np.array(sdf.TOWARD)), -1e9)
    img, nrm = E.img.copy(), E.nrm.copy()
    E.img[:], E.nrm[:], E.glow[:] = 0, 0, False
    E.img[on], E.nrm[on] = img[on], nrm[on]
    d = np.full(on.shape, -1e9)
    for dy, dx in ((0, 1), (1, 0), (0, -1), (-1, 0), (-1, -1), (0, -2), (-2, 0)):
        d = np.maximum(d, ink.beside(np.where(on, near, -1e9), dy, dx, -1e9))
    ring = ~on & (d > -1e8) & (near <= d + .9)
    E.img[ring] = (*(int(look.OUT[i:i + 2], 16) for i in (1, 3, 5)), 255)
    E.nrm[ring] = (128, 128, 255, 255)
