"""A pilgrim's wide felt hat, a small altar carried on the head: four candles burn on its brim and have run down over it, two of them either side of the
parish's sign pinned on the crown; a strip of scripture is tied round it, a page stuck behind that, and a lead seal lies on the brim at the end of its cord."""
import exact
from hook import *
from lib_hats import settled

TIP = about((0, 0, 39.4), turn_u(.10))
T = lambda f: (lambda q: f(TIP.back(q)))
polar = lambda a, r, z: (r * math.cos(math.radians(a)), r * math.sin(math.radians(a)) + .2, z)
EDGE = 6.0


def sag(r, a):
    """How high the brim lies, `r` out and `a` round."""
    return 39.55 - .055 * exact.sq(r - 2.6) + .1 * exact.cos(3 * a + .7)


# the candles: where round the brim (0 at their right, 90 ahead), how far out, how tall; then how far its wax has run, and where over the edge
STUBS = ((-38, 4.80, 1.4), (52, 4.55, 1.0), (123, 4.60, 1.6), (228, 4.85, 1.3))
RUNS = ((-45, 1.0), (57, .55), (117, .4), (129, 1.0), (222, 1.0))                                        # (where, how much of the way to the edge); 1 hangs from it
SEAL_AT, SLIP_AT, SIGN_AT, TOKEN_AT, KNOT_AT = 10, 22, 90, 250, 277
SEAL_R = 5.0                                                               # it lies on the brim, at the end of a short cord


def felt(q):
    return sdf.cone((0, .0, 39.7), (0, -.5, 42.0), 2.95, 1.9)(q)


def seen_(self, foot, h, page):
    """How much of a candle the crown and the page leave in sight, 0 to 1: one the hat hides has no flame, or that would burn on the crown."""
    seg, way = self.b.seg['head'], np.array(sdf.TOWARD)
    got = []
    for k in np.linspace(.1, 1.0, 7):
        p = np.array(self.b.at('head', TIP(plus(foot, (0, 0, h * k)))), float)
        q = TIP.back(seg.back(p + np.arange(.1, 9, .15)[:, None] * way))
        got.append(min((felt(q) - .15).min(), page(q).min()) > 0)
    return float(exact.middle(got))


@draws(Head, 'pilgrim')
def pilgrim(self):
    L, b = 'hat', 'head'
    lie = abs(self.b.pose.lean) > 1

    def brim(q):
        x, y, z = q[..., 0], q[..., 1] - .2, q[..., 2]
        r, a = exact.hypot(x, y), exact.angle(y, x)
        nick = .55 * exact.exp(-exact.sq((a + 2.05) / .07)) + .30 * exact.exp(-exact.sq((a - .42) / .05))      # torn at two places
        return np.maximum(np.abs(z - sag(r, a)) - .26, r - EDGE + nick) * .7
    self.add(L, 'pg_brim', b, T(brim), 'black', (TIP((0, .2, 39.3)), 6.4), 'h', .35)
    self.add(L, 'pg_felt', b, T(felt), 'black', (TIP((0, 0, 40.8)), 4.0), 'h', .35)
    self.add(L, 'pg_band', b, T(lambda q: np.maximum(felt(q) - .15, np.abs(q[..., 2] - 40.6) - .5) * .9), 'paper', (TIP((0, 0, 40.6)), 3.4))
    for d in (-9, 10):                                                          # its two ends, where it is tied behind
        p0, p1 = polar(KNOT_AT, 3.25, 40.45), polar(KNOT_AT + d, 4.6, 39.72)
        self.add(L, 'pg_tail', b, T(sdf.capsule(p0, p1, .36)), 'paper', (TIP(mix(p0, p1, .5)), 1.3))
    c = polar(SLIP_AT, 3.05, 41.45)                                              # the page, its foot under the band
    n = unit((math.cos(math.radians(SLIP_AT)), math.sin(math.radians(SLIP_AT)), .12))
    u = unit((-n[1], n[0], .22))
    page = cornered(c, (.86, 1.30, .17), .02, (u, tuple(np.cross(n, u)), n))
    self.add(L, 'pg_slip', b, T(page), 'page', (TIP(c), 2.0))
    for i, (a, r, h) in enumerate(STUBS):
        foot = polar(a, r, 39.42)
        top = plus(foot, (0, 0, h))
        if not lie and seen_(self, foot, h, page) < .5:
            continue
        self.add(L, 'pg_stub', b, T(lambda q, foot=foot, top=top: np.maximum(sdf.cone(foot, top, .64, .50)(q), foot[2] - .12 - q[..., 2])), 'tallow', (TIP(mix(foot, top, .5)), h / 2 + .8), 'w', .2)
        w = self.b.at(b, TIP(plus(top, (0, 0, .35))))
        if lie:                                                                 # they have gone out
            self.add(L, 'pg_wick', b, T(sdf.capsule(top, plus(top, (.1, 0, .75)), .17)), 'ink', (TIP(plus(top, (0, 0, .4))), .8))
        else:                                                                   # a flame goes up, however the head is held
            self.add(L, f'pg_flame{i}', b, sdf.cone(plus(w, (0, 0, .35)), plus(w, (0, 0, 1.62)), .55, .10), 'flame', (TIP(plus(top, (0, 0, .9))), 2.6), free=True)
    for a, k in RUNS:
        if k == 1 and not lie:                                                              # where it ran over the edge and set
            e = polar(a, EDGE - .05, sag(EDGE, math.radians(a)))
            self.add(L, 'pg_drip', b, T(sdf.cone(e, plus(e, (0, 0, -.60)), .28, .33)), 'tallow', (TIP(e), 1.4))
    e = TIP(polar(SEAL_AT, SEAL_R, sag(SEAL_R, math.radians(SEAL_AT)) + .72))
    self.add(L, 'pg_seal', b, sdf.sphere(e, .93), 'lead', (e, 1.1))
    return self


joined('pg_brim', 'pg_felt', 'pg_drip')


@paints('pg_brim', 'pg_felt', 'pg_band', 'pg_slip', 'pg_stub', 'pg_tail')
def _(P):
    q = TIP.back(P.r.reshape(-1, 3)).reshape(P.r.shape)
    x, y, z = q[..., 0], q[..., 1] - .2, q[..., 2]
    r, a = exact.hypot(x, y), np.degrees(exact.angle(y, x))
    b, up = P.on('pg_brim'), P.n[..., 2] > 0
    round_ = lambda at: np.abs((a - at + 180) % 360 - 180)
    P.as_(b & up & (np.abs(r - 5.42) < .19) & (np.mod(a, 10) < 5.6), 'hose')               # stitched round
    P.dark(b & up & (r < 3.5), .9)                                                       # in the crown's shade
    P.as_(b & up & (r > 5.80) & (P.fbm(.9, 7) > .52), 'hose')                                   # and rubbed pale at the edge
    P.dark(P.on('pg_felt') & (z > 41.6) & (np.abs(x + .1) < .24) & (np.abs(y + .7) < 1.5), 1.3)     # pinched along the top
    wax = np.zeros(b.shape, bool)
    for at, r0, h in STUBS:
        c = polar(at, r0, 0)
        wax |= exact.hypot(x - c[0], y + .2 - c[1]) < .88 + .35 * (P.fbm(.7, 3) - .5)
    for at, k in RUNS:
        s = np.radians(round_(at)) * r
        wax |= (s < .34 - .10 * (r - 4.5)) & (r > 4.4) & (r < 4.9 + 1.2 * k)
    P.as_(b & up & wax, 'tallow')
    P.dark(b & up & wax, 1.0)
    w = P.on('pg_band')
    P.dark(w & (np.abs(z - 40.6) < .16) & (P.noise(np.stack([a * .11, z * 0, z * 0], -1), 1.0, 5) > .42), 2.4)     # a line of its verse
    P.dark(w & (P.fbm(1.0, 9) > .60), 1.0)
    s = P.on('pg_slip')
    P.dark(s & (np.mod(z + .05 * x, .70) < .33) & (z < 42.45) & (z > 41.2), 2.2)


FIRE = look.AMBER
LEAD = dict(A=look.METAL[4], a=look.SOOT[7], b=look.METAL[3], m=look.SOOT[5], d=look.SOOT[4], c=look.SOOT[2])
SEAL = ('.AAab.', 'Abccbm', 'acbbcm', 'acbmcd', 'bmccmd', '.mmdd.')
SIGN = {7: ('.ggggg.', 'g..h..d', 'g..h..d', '.g.h.d.', '.g.h.d.', '.g.h.d.'), 5: ('.ggg.', 'g.h.d', 'g.h.d', 'g.h.d', '.ghd.')}
GOLD = dict(g=look.GILT[4], h=look.GILT[5], d=look.GILT[3])


@ends('pilgrim')
def _(E):
    fr, s = E.frame, E.s
    named_ = [n.split('#')[0] for n in fr.names]
    mask = lambda n: np.isin(fr.part, [i for i, m in enumerate(named_) if m == n]) & fr.hit & (E.img[..., 3] > 0)
    hat = np.isin(fr.part, [i for i, m in enumerate(named_) if m in ('pg_felt', 'pg_band', 'pg_brim')]) & fr.hit
    # a flame: orange, yellow within, white at its heart
    for i in range(len(STUBS)):
        m = mask(f'pg_flame{i}')
        if not m.any():
            continue
        ys, xs = np.nonzero(m)
        y1, tall = ys.max(), max(ys.max() - ys.min() + 1, 5)
        cx = float(np.median(xs[ys > y1 - 3])) if (ys > y1 - 3).any() else float(exact.middle(xs))
        for y, x in zip(ys, xs):
            t, u = (y1 - y) / tall, abs(x - cx)
            E.put(x, y, FIRE[4] if u < .9 and t < .50 else FIRE[3] if u < .9 and t < .75 or u < 1.6 and t < .30 else FIRE[2])
    # the seal and its cord
    if E.seen('head', (0, 0, 1)) > .15:
        way = [E.texel('head', TIP(polar(SEAL_AT, r, sag(r, math.radians(SEAL_AT)) + .3))) for r in np.linspace(3.1, SEAL_R - .7, 6)]
        E.line(way, look.LINEN[4], mask('pg_brim') | mask('pg_band'))
    E.stamp(E.texel('head', TIP(polar(SEAL_AT, SEAL_R, sag(SEAL_R, math.radians(SEAL_AT)) + .72))), SEAL, LEAD, on=mask('pg_seal'))
    # what is pinned on the crown
    for a, z, rows, small, ink_ in ((SIGN_AT, 42.0, SIGN[7], SIGN[5], GOLD), (TOKEN_AT, 42.0, ('.Aab.', 'Accbm', 'acbbm', 'bbbmd', '.mmd.'), None, LEAD)):
        n = E.seen('head', polar(a, 1, .35))
        if n > .45:
            r0 = 2.95 - (z - 39.7) * .46
            E.stamp(E.texel('head', TIP(plus(polar(a, r0 + .3, z), (0, -.6, 0)))), rows if n > .72 or not small else small, ink_, on=hat)
    settled(E)
