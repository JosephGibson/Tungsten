"""A stilt in place of a leg, right or left: an iron cup strapped on at the knee, one sprung strut under it, an ankle on a pin, and
a narrow foot with a plate at its toe."""
import exact
from hook import *
from lib_legs import *
adds('leg', 'stilt', sides='l')


@draws(Person, 'leg_stilt')
def leg_stilt(self, s, cuffed=False):
    L, b, ft, k, a = 'limb', f'shin{s}', f'foot{s}', KNEE[s], ANKLE[s]
    at = shin_place(s)
    # the cup, its rim, two straps round it with a buckle each, and the socket the strut is bolted in
    self.add(L, 'st_cup', b, beam(plus(k, (0, 0, .9)), at(.425), 1.58, 1.22), 'lg_dark', (at(.16), 3.6))
    for t, r in ((.08, 1.70), (.335, 1.46)):
        self.add(L, 'st_strap', b, beam(at(t - .038), at(t + .038), r), 'lg_thong', (at(t), 2.4))
        c = at(t, .55, r + .04)
        self.add(L, 'st_buckle', b, cornered(c, (.44, .22, .50), .03), 'lg_bright', (c, .8))
    self.add(L, 'st_socket', b, beam(at(.41), at(.50), .98, .80), 'lg_mid', (at(.455), 1.6))
    # the strut: one leaf of spring steel, bowed back at the calf
    way = (at(.45), at(.57, 0, -.45), at(.73, 0, -1.02), at(.89, 0, -.66), at(1.0, 0, .0))
    self.add(L, 'st_leaf', b, leaf(way, .50, .38), 'lg_bright', (at(.72, 0, -.5), 3.6))
    # the ankle's pin, and the foot: a narrow bar, a plate at its end
    self.add(L, 'st_eye', b, across(a, .56, .66), 'lg_mid', (a, 1.0))
    self.add(L, 'st_pin', ft, across(a, .92, .40), 'lg_bright', (a, 1.2))
    self.add(L, 'st_post', ft, cornered(plus(a, (0, .05, -.80)), (.46, .56, .70), .05), 'lg_dark', (plus(a, (0, .05, -.80)), 1.1))
    self.add(L, 'st_foot', ft, hull((2.45 * s, .3, .50), [((1, 0, 0), .58), ((0, .10, .995), .34), ((0, 1, 0), 2.2), ((0, -1, 0), 2.0), ((0, -.5, .86), 1.02), ((0, 0, -1), .45)]), 'lg_dark', ((2.45 * s, .3, .5), 2.4))
    self.add(L, 'st_toe', ft, hull((2.47 * s, 2.55, .42), [((1, 0, 0), .82), ((0, .22, .975), .36), ((0, 1, 0), 1.12), ((0, -1, 0), .80), ((0, 0, -1), .37)]), 'lg_plate', ((2.47 * s, 2.6, .46), 1.5))
    return self


@paints('st_cup', 'st_socket', 'st_eye', 'st_post', 'st_foot', 'st_toe', 'st_leaf')
def _(P):
    worn(P, P.on('st_cup', 'st_socket', 'st_foot'))
    toe = P.on('st_toe')
    worn(P, toe, grain=.2, soot=.6)
    P.light(toe, .5)
    P.light(toe & (P.y > 3.1), 1.0)
    P.dark(toe & (exact.hypot(P.ax - 2.47, P.y - 2.25) < .26), 1.6)              # the bolt that holds it
    bar = P.on('st_leaf')
    P.as_(bar & ((P.z > 6.55) | (P.z < 2.9)) & (P.fbm(.7, 5) > .40), 'lg_stain')                    # rust under the socket and over the ankle, bright between
    P.as_(P.on('st_foot', 'st_post') & (P.fbm(.75, 33) > .60), 'lg_stain')


@ends('leg_stilt_r', 'leg_stilt_l')
def _(E):
    tidy(E)
