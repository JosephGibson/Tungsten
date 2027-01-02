"""An iron leg driven by a piston: a dark sleeve under the knee, a bright rod out of it, a pinned ankle with a second, thinner rod to the
heel behind it, and a low split foot with a plate over the toes."""
import exact
from hook import *
from lib_legs import *


@draws(Person, 'leg_piston')
def leg_piston(self, s, cuffed=False):
    L, b, ft, k, a = 'limb', f'shin{s}', f'foot{s}', KNEE[s], ANKLE[s]
    at = shin_place(s)
    self.add(L, 'pn_joint', b, cornered(k, (1.40, 1.45, 1.45), .05, (X, unit((0, .75, .66)), unit((0, -.66, .75)))), 'lg_dark', (k, 2.6))
    self.add(L, 'pn_hub', b, across(k, 1.72, .72), 'lg_mid', (k, 2.0))
    # the sleeve, and the nut its rod runs in
    self.add(L, 'pn_case', b, beam(at(.13), at(.48), 1.40, 1.26), 'lg_dark', (at(.30), 3.0))
    self.add(L, 'pn_nut', b, beam(at(.46), at(.53), 1.52), 'lg_mid', (at(.495), 2.0))
    self.add(L, 'pn_rod', b, sdf.cylinder(at(.50), at(.94), .50), 'lg_bright', (at(.72), 2.8))
    # the ankle: an eye on a pin between two cheeks of the foot, the pin's heads as wide as the sleeve
    self.add(L, 'pn_eye', b, across(a, .60, .80), 'lg_mid', (a, 1.2))
    self.add(L, 'pn_pin', ft, across(a, 1.28, .56), 'lg_bright', (a, 1.7))
    for o in SIDES:
        c = plus(a, (.80 * o, .0, -.60))
        self.add(L, 'pn_cheek', ft, cornered(c, (.22, .78, .80), .05), 'lg_dark', (c, 1.3))
    # the rod behind it, from a lug on the sleeve to the spur of the heel wherever the foot has turned it
    p0, p1 = self.b.at(b, at(.42, 0, -1.65)), self.b.at(ft, (2.45 * s, -2.75, .95))
    pm = mix(p0, p1, .36)
    self.add(L, 'pn_lug', b, cornered(at(.42, 0, -1.35), (.40, .62, .42), .05), 'lg_mid', (at(.42, 0, -1.35), 1.0))
    self.add(L, 'pn_thin', b, sdf.capsule(p0, p1, .26), 'lg_bright', (at(.70, 0, -1.9), 6.0), free=True)
    self.add(L, 'pn_tube', b, sdf.capsule(p0, pm, .46), 'lg_dark', (at(.55, 0, -1.8), 2.8), free=True)
    # the foot: a heel with its spur and a sole in one, and two plates for toes
    self.add(L, 'pn_foot', ft, hull((2.45 * s, -.1, .60), [((1, 0, 0), 1.10), ((0, 1, 0), 2.0), ((0, -1, 0), 2.95), ((0, .25, .97), .52), ((0, -.36, .93), .86), ((0, 0, -1), .52), ((.55, -.83, 0), 2.05)]), 'lg_dark', ((2.45 * s, -.3, .65), 3.1))
    for o in SIDES:                                                        # each a chisel, a little splayed, daylight between them
        c, r = (2.48 * s + .66 * o, 2.30, .52), turn_z(-.10 * o)
        toe = hull((0, 0, 0), [((1, 0, 0), .47), ((0, .24, .97), .54), ((0, 1, 0), 1.72), ((0, -1, 0), 1.25), ((0, 0, 1), .68), ((0, 0, -1), .44), ((.66, .75, 0), 1.42), ((0, .75, .66), 1.34)])
        self.add(L, 'pn_toe', ft, lambda q, c=np.array(c), r=np.array(r), toe=toe: toe(exact.by(q - c, r)), 'lg_mid', (plus(c, (0, .2, .1)), 1.95))
    return self


@paints('pn_joint', 'pn_hub', 'pn_case', 'pn_nut', 'pn_eye', 'pn_cheek', 'pn_lug', 'pn_foot', 'pn_toe', 'pn_rod')
def _(P):
    case, toe = P.on('pn_case'), P.on('pn_toe')
    worn(P, P.on('pn_joint', 'pn_nut', 'pn_foot') | case)
    worn(P, toe, grain=.2, soot=.6)
    P.dark(toe, .7)
    P.light(toe & (P.y > 3.35), 1.5)                                       # the ground keeps their tips bright
    P.dark(toe & (np.abs(P.y - 1.62) < .17), 1.2)                          # each on a hinge at the ball of the foot
    P.dark(P.on('pn_rod') & (P.z < 3.0), .8)                               # old grease where the rod does not reach
    # old rust: run from the nut's bolts, round the ankle, in the seam behind the toes
    P.as_((P.on('pn_foot', 'pn_cheek') & (P.fbm(.75, 33) > .60)) | (P.on('pn_case', 'pn_nut') & (P.z < 7.6) & (P.fbm(.8, 21) > .56)) | (toe & (P.y < 1.8) & (P.fbm(.7, 41) > .52)), 'lg_stain')


PLATE = {3: ('aaaa', 'akka', 'aaaa'), 2: ('aaa', 'aka', 'aaa')}


@ends('leg_piston_r', 'leg_piston_l')
def _(E):
    """The maker's plate, on the front of the sleeve."""
    tidy(E)
    s = 1 if E.piece.endswith('_r') else -1
    at = shin_place(s)
    k = E.seen(f'shin{s}', (0, 1, 0))
    if k > .30:
        on = np.array([n.startswith('pn_case') for n in E.frame.names] + [False])[E.frame.part]
        E.stamp(E.texel(f'shin{s}', at(.31, 0, 1.36)), PLATE[3 if k > .5 else 2], {'a': METAL[3], 'k': METAL[1]}, on=on)
