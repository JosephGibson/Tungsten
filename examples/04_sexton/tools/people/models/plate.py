"""The Wardens' plate as it was, put right on every body: the red cloth hangs from the belt, stays under it, and lies over the knees of someone low; the seal on the
breast is lead, struck with a ring; the neck in it is the wearer's own, a piece by itself in their own skin. A champion's plate shows whose it is: a chain
across the belly with a seal on it, and a page sealed to the left shoulder."""
import functools
from lib_small import *
from cloth import DOWN_
leans('pads')
WHOLE = Person.plate                                                       # the Wardens', its shoulders off: `pads.py`
GIANT = BODY == 'giant'
HALF = 1.65 * BUILD['x'][1]                                                # as wide as the hips are, so that the cloth's trim runs at its edges on every body


def loin(self):
    """The law's cloth, before and behind: never above the belt it hangs from, and over whatever knee is under it."""
    low = self.legs[1][2][2] <= 17.5 - DOWN_
    apart_ = abs(self.legs[1][1][2] - self.legs[-1][1][2])
    crouched = low and apart_ > 5.5 * LEGS and self.legs[1][2][2] < 12
    creeping = low and not crouched and apart_ > 1 and abs(self.b.pose.lean) < 1
    m = self.b.own_at('hips', PELVIS)

    def cloth_(p):
        o = self.own(p)
        d = self.sheath(p, 9.0, 22.2, lambda t: 3.2 + .85 * t, follow=.8, folds=.10, waves=7, wind=1.6, over=1.75 if low else 1.3, sheet=.5 * (GIANT or low))
        if low:                                                          # the lap may rise past the waist, but not against the belly
            d = np.maximum(d, (self.q('chest', p)[..., 2] - 22.4) - 4 * np.maximum(self.trunk(p) - 1.6, 0))
        if crouched or creeping:                                         # ahead it hangs from the belt, to the ground or as far as it is long, between one knee and the other
            _, by, bz = self.b.own_at('hips', (0, 3.45, 21.9))
            way = ((by + .1, bz + .5), (by + 1.3, bz - .5), (by + 2.0, bz - 2.2), (by + 2.3, bz - 5.0), (by + 2.1, .3 if crouched else bz - 11.6 * LEGS))
            hung = functools.reduce(np.minimum, (seg2(o[..., 1], o[..., 2], a, b)[0] for a, b in zip(way, way[1:]))) - .27
            d = np.minimum(np.maximum(d, o[..., 1] - m[1]), hung)
        return np.maximum(d, np.abs(o[..., 0] - m[0]) - HALF) * .9
    return cloth_


@draws(Person, 'plate')
def plate(self):
    WHOLE(self)
    laid, keep = abs(self.b.pose.lean) > 1, []
    for p in self.parts:
        n = p.name.split('#')[0]
        if p.layer != 'plate':
            pass
        elif n in ('seal', 'verse') or n == 'aerial' and laid:
            continue
        elif n == 'neck':                                                  # it only says where the collar's far side is out of sight
            p.layer = 'under'
        elif n == 'loin':
            p.dist = loin(self)
        keep.append(p)
    self.parts = keep
    if laid:                                                               # what a frame has room for, beside the head of someone on their back
        self.add('plate', 'aerial', 'chest', sdf.capsule((-2.2, -4.5, 31.0), (-2.5, -4.8, 38.6), .19), 'iron', ((-2.4, -4.7, 34.8), 4.4))
    self.at_seal = self.on_front(-2.75, 28.5, 1.55)
    if GIANT:
        rest = spline([(3.15, 3.2, 28.3), (2.2, 3.7, 27.0), (.9, 3.9, 26.2), (-.6, 3.9, 25.9), (-1.9, 3.7, 26.4), (-3.1, 3.1, 27.5)])
        self.chain_ = where_(self, 'chest', rest)
    return self


LEAD = dict(A=look.METAL[4], a=look.SOOT[7], b=look.METAL[3], m=look.SOOT[5], d=look.SOOT[4], c=look.SOOT[2], i=look.OUT)
RING6 = ('..ii..', '.iAai.', 'iabbmi', 'Abccbi', 'acbbci', 'acbmci', 'bmccmi', 'imddii', '.iiii.')
LINK, ON_EDGE = ('.hhhh.', 'hmiimd', 'mi..id', 'mi..id', 'mmiidd', '.dddd.'), ('.hh.', 'hmmd', 'mmdd', '.dd.')
IRON_ = look.METAL


@ends('plate')
def _(E):
    if E.seen('chest', (0, 1, 0)) < .25:
        return
    breast = np.isin(E.frame.part, [i for i, n in enumerate(E.frame.names) if n.split('#')[0] in ('breast', 'yoke_', 'suit', 'lames')]) & E.frame.hit
    x, y = E.texel('chest', E.s.at_seal)
    E.stamp((x, y), RING6, LEAD, on=breast)
    if GIANT and E.name != 'lying':
        T_ = np.array(E.s.chain_)
        ax, ay = (T_[:, 0] - T_[:, 1]) / G, (T_[:, 0] + T_[:, 1]) / (2 * G) - T_[:, 2]
        at = np.stack([(ax + E.anchor[0]) * TEX - E.x0, (ay + E.anchor[1]) * TEX - E.y0], -1)
        links = evenly(at, T_, 4.4, 1.0)
        tone = dict(h=IRON_[4], m=IRON_[3], d=IRON_[1], i=look.OUT)
        for edge in (0, 1):
            for i, (a, P, h) in enumerate(links):
                if i % 2 == edge:
                    r = ON_EDGE if edge else LINK
                    for dx, dy in ((-1, 0), (1, 0), (2, 0), (0, -1), (0, 1), (0, 2), (1, 1)):
                        E.stamp((a[0] + dx, a[1] + dy), tuple(''.join('i' if c != '.' else '.' for c in q) for q in r), tone, on=breast)
                    E.stamp(a, r, tone, on=breast)
        a = links[int(len(links) * .66)][0]
        E.stamp((a[0], a[1] + 7), RING6, LEAD, on=breast)


PG = look.MATERIALS['page'].ramp
PAGE = ('iiiiiiiii', 'ilpppppqi', 'ilpppppqi', 'ilttptpqi', 'ilpppppqi', 'ilptttpqi', 'ilpppppqi', 'ilttpttqi', 'ilpppppqi', 'ilpttptqi', 'ilpppppqi', 'ilttttpqi', 'ilppppqqi', 'ippqppqqi', 'iqqiqqiqi', '.ii.ii.i.')


@ends('pad_l')
def _(E):
    if not GIANT:
        return
    n = (-.42, .80, .42)
    if E.seen('chest', n) < .35:
        return
    x, y = E.texel('chest', (-6.0, 1.75, 31.7))
    ink_ = dict(l=PG[-1], p=PG[-2], q=PG[-3], t=PG[1], i=look.OUT)
    E.stamp((x, y), PAGE, ink_)
    E.stamp((x, y - 7), RING6, LEAD)
