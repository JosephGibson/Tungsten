"""Their own leg and boot in irons: a flat bar down either side, hinged at the knee and again at the ankle, a stirrup under the boot, and three
straps, below the knee, round the boot's shaft and over the instep; the shaft's is buckled in brass, and a lead seal hangs at the instep."""
import exact
from hook import *
from boot import plain_boot
from lib_legs import *
adds('leg', 'braced', metal=False)
FAR = {1: 2.05, -1: 1.92}                                                    # how far off the bone a bar stands, outside and inside: a coat's skirt still covers it
NEAR = 1.48                                                                  # and at the knee, where a works suit's trouser has to
STRAPS = ((9.0, .52, 1.80, .22), (5.35, .44, 1.52, .22))                     # round the shin: how high, half as wide, what it goes round, the leather


def band(s, z0, h, r, off):
    def dist(q):
        z = q[..., 2]
        x, y = q[..., 0] - exact.interp(z, [2.2, 7.2], [2.34, 2.29]) * s, q[..., 1] - exact.interp(z, [2.2, 7.2], [-.35, .20])
        return np.maximum(exact.hypot(x, y) - r - off, np.abs(z - z0) - h) * .9
    return dist


@draws(Person, 'leg_braced')
def leg_braced(self, s, cuffed=False):
    plain_boot(self, s)
    L, b, ft, th, k, a = 'limb', f'shin{s}', f'foot{s}', f'thigh{s}', KNEE[s], ANKLE[s]
    at = shin_place(s)
    for z, h, r, off in STRAPS:
        self.add(L, 'bl_strap', b, band(s, z, h, r, off), 'lg_hide', ((2.3 * s, 0, z), r + 1.4))
    for o in SIDES:
        x, out = FAR[o] * o, o * s
        self.add(L, 'bl_bar', b, oval([at(-.02, NEAR * o), at(.27, (NEAR + .04) * o), at(.45, x), at(1.0, x)], .27, .44), 'lg_steel', (at(.5, x), 5.2))
        n = NEAR * o * s
        self.add(L, 'bl_bar', th, oval([plus(k, (n, 0, 0)), plus(k, (n, -.12, 2.6))], .27, .44), 'lg_steel', (plus(k, (n, -.05, 1.3)), 1.9))
        self.add(L, 'bl_hinge', b, sdf.cylinder(plus(k, (n - .22 * out, 0, 0)), plus(k, (n + .30 * out, 0, 0)), .90, .05), 'lg_iron', (plus(k, (n, 0, 0)), 1.2))
        self.add(L, 'bl_joint', ft, sdf.cylinder(plus(a, ((FAR[o] - .30) * out, 0, 0)), plus(a, ((FAR[o] + .16) * out, 0, 0)), .86, .10), 'lg_iron', (plus(a, (x * s, 0, 0)), 1.2))
        self.add(L, 'bl_bar', ft, oval([plus(a, (x * s, 0, .2)), plus(a, (x * s, 0, -1.93))], .27, .44), 'lg_steel', (plus(a, (x * s, 0, -.86)), 1.5))
    m = (FAR[1] - FAR[-1]) / 2 * s                                          # the tread, from bar to bar
    self.add(L, 'bl_tread', ft, cornered((a[0] + m, a[1] + .05, .12), ((FAR[1] + FAR[-1]) / 2 + .10, .44, .22), .04), 'lg_steel', ((a[0] + m, a[1] + .05, .12), 2.4))
    foot = sdf.cone((2.35 * s, -.7, 1.25), (2.6 * s, 2.7, .95), 1.25, 1.0)  # the boot's own
    self.add(L, 'bl_strap', ft, lambda q: np.maximum(foot(q) - .20, np.abs(q[..., 1] - .45 - .55 * (q[..., 2] - 1.4)) - .36) * .85, 'lg_hide', ((2.45 * s, .7, 1.4), 2.7))
    return self


@paints('bl_bar', 'bl_hinge', 'bl_joint', 'bl_tread', 'bl_strap')
def _(P):
    bar, joint = P.on('bl_bar', 'bl_tread'), P.on('bl_hinge', 'bl_joint')
    worn(P, joint, edge=.9, soot=.5)
    any_, lit_ = marks.rims(P.frame.part, bar)
    P.light(bar & lit_, .7)
    P.shift += np.where(bar, (P.fbm(.8, 7) - .5) * .7, 0)
    P.as_((P.on('bl_joint') & (P.fbm(.7, 17) > .58)) | (bar & any_ & ~lit_ & (np.abs(P.z - 4.3) < .8) & (P.fbm(.8, 5) > .50)), 'lg_rust')   # what has run from the strap, on the side away from the light


BUCKLE = {3: ('aaa', 'aka', 'bbb'), 2: ('aa', 'ka', 'bb')}
LEAD = {4: ('.ll.', 'lddm', 'lmdm', '.mm.'), 3: ('.l.', 'ldm', '.m.')}


@ends('leg_braced_r', 'leg_braced_l')
def _(E):
    tidy(E)
    s = 1 if E.piece.endswith('_r') else -1
    names = np.array([n.split('#')[0] for n in E.frame.names] + [''])[E.frame.part]
    k = E.seen(f'shin{s}', (0, 1, 0))
    if k > .35:
        E.stamp(E.texel(f'shin{s}', (2.3 * s, 1.75, 5.35)), BUCKLE[3 if k > .55 else 2], {'a': BRASS[4], 'b': BRASS[3], 'k': SOOT[1]}, on=np.isin(names, ('bl_strap', 'shaft')))
    k = E.seen(f'foot{s}', (0, .8, .6))
    if k > .5:
        E.stamp(E.texel(f'foot{s}', (2.45 * s, 1.0, 2.15)), LEAD[4 if k > .6 else 3], {'l': SOOT[7], 'd': SOOT[4], 'm': SOOT[5]}, on=np.isin(names, ('bl_strap', 'foot', 'shaft')))
    for o in SIDES:                                                         # the pin each ankle turns on
        if E.seen(f'foot{s}', (o * s, 0, 0)) > .5:
            E.stamp(E.texel(f'foot{s}', plus(ANKLE[s], ((FAR[o] + .26) * o * s, 0, 0))), ('kk', 'ki'), {'k': SOOT[1], 'i': SOOT[4]}, on=np.isin(names, ('bl_bar', 'bl_joint')))
