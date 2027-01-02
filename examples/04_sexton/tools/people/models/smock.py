"""The smock: gathered to a yoke, tied in with a cord, the parish's sign printed on its back, patched, and black at the hem. Its sleeves are
`upr_rolled`."""
from cloth import *
from look import CLOTH
import exact
import skull as S_
CORD, LONG_ = 24.0, 10.3


@draws(Person, 'smock')
def smock(self):
    L, C = 'smock', 'cloth'

    def body(p):
        q = self.q('chest', p)
        x, y, z = q[..., 0], q[..., 1], q[..., 2]
        u = about(q)
        slit = z - (33.75 - 2.3 * ramp(y, .2, 2.0) * (1 - clamp(np.abs(x) / 1.15)))
        blouse = .38 * exact.exp(-exact.sq((z - CORD - 1.45) / .95)) - .16 * exact.exp(-exact.sq((z - CORD) / .55))
        g, k = pleat(u, 10, .7, .8)
        fold = .36 * k * (1 - g) * np.sqrt(FOLDK) * (ramp(z, 31.0, 28.6) * .45 + .85 * ramp(z, 28.0, 25.2))
        fold = fold * np.where(y < 0, ramp(np.abs(x), 1.9, 2.7) + .9 * ramp(z, 26.8, 25.8), 1.0).clip(0, 1)               # it lies flat under the sign
        yoke = .12 * (z > 30.95 - .10 * np.abs(x))
        return np.maximum(self.trunk(p) - np.maximum(T1 + blouse - fold + yoke, .37), slit) * .8
    self.add(L, 'sm_body', 'chest', body, C, ((0, 0, 26.5), 9.8), 's', .7, free=True)
    by_the_neck(self, S_.neck_of)
    S = hang(self, L, 'sm_skirt', C, LONG_, lambda t: 1.8 + 1.60 * exact.raised(t, .8), n=6, deep=(.16, 1.15), seed=1.7, gather=.30, top=CORD - .1, group='s', over=.46, sheet=.44, ragged=.24, follow=.70)
    waist = round_waist(self, S, T1 + .16, 1.84)

    def cord(p):
        q = self.q('chest', p)
        return (exact.hypot(waist(p) - .10, q[..., 2] - CORD + .08 * exact.sin(3 * about(q))) - .40) * .8
    self.add(L, 'sm_cord', 'chest', cord, C, ((0, 0, CORD), 6.4), free=True)
    return self


joined('sm_body', 'sm_skirt', 'sm_cord')
SIGN = ('...aaaaa...', '.aa.....aa.', '.a.......a.', 'a.........a', '...........', '..b..b..b..', '..a..a..a..', '..a..a..a..', '..a..a..a..', '..a..b..a..')      # as the parish prints it, the same whichever way about it is seen
TIE = ('.aab..', '.bbcd.', '.ad.ad', '.ad.ad', '.bd.bd', '.ad.ad', '.ad.aa', '.bd.cd', '.ad...', '.aa...', '.cd...')


@ends('smock')
def _(E):
    """What is told by single texels: the sign and the cord's ends."""
    soft_ink(E, 'sm_body', 'sm_skirt', 'sm_cord')
    shut(E)
    to = {'a': CLOTH[5], 'b': CLOTH[4], 'c': CLOTH[3], 'd': CLOTH[0], 'l': CLOTH[5]}
    if E.seen('chest', (0, -1, 0)) > .45:
        at = on_face(E, ('sm_body',), 0, 28.7, ahead=False)
        if at:
            E.stamp(at, SIGN, to)
    if E.seen('chest', (0, 1, 0)) > .3:
        at = on_face(E, ('sm_cord',), 1.55, CORD)
        if at:
            E.stamp((at[0], at[1] - 1), TIE, to, middle=(1.5, 0))


@paints('sm_body', 'sm_skirt', 'sm_cord')
def _(P):
    b, k, c = P.on('sm_body'), P.on('sm_skirt'), P.on('sm_cord')
    x, y, z, ax = P.x, P.y, P.z, P.ax
    t, u, w, deep = P.field('t'), P.field('u'), P.field('w', .5), P.field('deep', .5)
    inside = k & (P.field('in') > .24)
    k = k & ~inside
    P.dark(inside, 2.3)
    P.shift += np.where(b | k, (P.fbm(.30, 3) - .5) * .35, 0)
    # the yoke's seam and its thread; the slit's faced edge and its tie
    seam = z - 30.85 + .10 * ax
    P.dark(b & (np.abs(seam) < .17), 1.6)
    stitches(P, b, seam - .50, exact.angle(x, y) * 3.4, .8, 1.0)
    f = b & (y > .5)
    P.dark(f & (np.abs(ax - .16) < .16) & (z < 31.6) & (z > 29.6), 1.8)
    P.light(f & (ax > .3) & (ax < .72) & (z > 29.7) & (z < 33), .7)
    P.dark(f & (np.abs(z - 29.5) < .16) & (ax < .75), 1.3)
    # gathers over the cord
    g, _ = pleat(about(P.r), 10, .7, .8)
    low = b & (z < 27.4) & (z > CORD) & ((y > 0) | (ax > 2.1))
    P.dark(low & (g < .16) & (z < 26.6), 1.0)
    P.light(low & (g > .84), .6)
    # the skirt: two or three folds go all the way down, the rest die out; quiet cloth between
    p1 = patch(P, k, (u - .62) * 3.6, (t - .56) * 10.3, 1.35, 1.45)
    p2 = patch(P, k, (u + 2.45) * 3.6, (t - .44) * 10.3, 1.45, 1.6, tone=.9, seam=1.6)              # and one behind
    long_, free_ = deep > .80, k & ~p1 & ~p2
    P.dark(free_ & (w < .10) & (long_ | (t < .50)), 1.3)
    P.dark(free_ & (w >= .10) & (w < .28) & long_ & (t > .14), .6)
    P.light(free_ & (w > .90) & long_ & (t > .20), .5)
    P.dark(k & (z > CORD - 1.15), 1.2)                                                            # under the cord
    for u0, v in ((-1.05, 1.0), (1.42, -1.2)):                                                    # where its wearer wipes their hands: tallow, and soot
        spot_ = k & (exact.hypot((u - u0) * 3.4 / 1.0, (t - .24) * 10.3 / 1.7) < 1)
        P.shift += np.where(spot_, v, 0)
    low_ = P.field('low') > 0
    P.dark(k & (np.abs(t - .895) < .016), 1.2)                                                    # turned up and sewn, worn pale along its edge
    grime(P, k & (~low_ | (t > .90)), t, u, .76, 1.7)
    mud = P.noise(np.stack([u * 5.2, 0 * u, 0 * u + 7], -1), 1.0, 5)
    P.dark(k & ~low_ & (t > 1.04 - .30 * mud), 1.0)                                               # and what it dragged through
    P.light(k & (t > .955) & (t < .99) & (low_ | (P.fbm(.8, 12) > .52)), 1.3)
    P.light(c, 1.7)                                                                               # a rope of pale hemp, laid in strands, its shade on the cloth under it
    P.dark(c & (z < CORD - .16), 1.7)
    P.dark(c & (np.mod(exact.angle(x, y) * 6.5 + z * 2.2, 1.0) < .30), 1.5)


named('smock')
