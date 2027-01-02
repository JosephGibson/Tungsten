"""The works' leather apron, in full: a bib under crossed straps, a page and a seal, a number plate with its glass, a square buckle, a pocket, and
a marlinspike at the left hip. It is a sheet now and open behind: it hangs before the legs of someone standing, and lies over the thighs and down the shins of someone
low. The seal is lead."""
import exact
from cloth import *
AP_BELT, AP_LONG = 22.9, 12.2


def apart(self, end):
    """Half the way from one knee to the other (0), or from ankle to ankle (1)."""
    a, b = (np.array(self.b.own_at(f'shin{s}', KNEE[s]) if end == 0 else self.legs[s][2]) for s in SIDES)
    return float(exact.length(a - b)) / 2


Person.apart = apart
WIDE_ = lambda z: exact.interp(z, [21.0, 24.6, 28.5, 31.7], [4.5, 4.15, 2.75, 2.40])
SIDE_ = lambda t: 1.10 + .10 * t                                              # how far round it goes to either side of the middle
LTHR = look.LEATHER


@draws(Person, 'apron')
def apron(self):
    L, H = 'apron', 'leather'

    low = self.legs[1][2][2] <= 17.5 - DOWN_
    wide = lambda t: exact.interp(t, [0, .6, 1], [4.7, max(4.7, self.apart(0) + 2.7), max(4.7, self.apart(1) + 2.4)]) * HEMK      # stiff: it stretches from knee to knee, however far apart they are
    S = hang(self, L, 'ap_fall', H, AP_LONG, lambda t: 3.16 + .85 * t - .42 * exact.exp(-exact.sq(t / .07)), n=5, deep=(.02, .32), seed=2.6, top=AP_BELT - .1, group='a', over=1.0, follow=.90, narrow=.25, ragged=.10, sheet=.40,
             open_=lambda t, u: (np.abs(u) - SIDE_(t)) * 3.3, extra=(lambda t, u: .35) if low else None,
             low_=lambda t, x, y: np.maximum(np.abs(x) - wide(t), .25 - y))                    # outside all that is worn under it, standing and low

    lap = S.lap
    S.lap = lambda p: (lambda x, y: (x, np.minimum(y, self.q('hips', p)[..., 1] + 1.2)))(*lap(p))                    # none of it behind the hips

    def bib(p):
        q = self.q('chest', p)
        x, y, z = np.abs(q[..., 0]), q[..., 1], q[..., 2]
        top = z - 31.7 + .35 * exact.exp(-exact.sq(x / 1.3))                            # it sags between its straps
        return np.maximum(np.maximum(smin(self.trunk(p) - T2 - .04, S.laid(p)[0] + .1 if low else S.at(p)[0] - 2.5 * HEMK, .5), x - WIDE_(z) - (1.2 * ramp(z, 26.0, 23.6) if low else 0)), np.maximum(np.maximum(top, 21.8 - z), -y)) * .82
    self.add(L, 'ap_bib', 'chest', bib, H, ((0, 1, 26.6), 7.6), 'a', .4, free=True)
    def straps(p):
        q = self.q('chest', p)
        x, y, z = q[..., 0], q[..., 1], q[..., 2]
        front = np.abs(np.abs(x) - exact.interp(z, [31, 34], [2.10, 2.75])) - .46
        rear = np.minimum(np.abs(x - exact.interp(z, [AP_BELT, 34], [-3.1, 2.75])), np.abs(x + exact.interp(z, [AP_BELT, 34], [-3.1, 2.75]))) * .94 - .46
        line = np.where(y > -.4, np.maximum(front, 30.7 - z), np.maximum(rear, AP_BELT - z))
        return np.maximum(self.trunk(p) - T2 - .10, line) * .8
    self.add(L, 'ap_strap', 'chest', straps, 'strap', ((0, 0, 28.6), 8), free=True)

    around = lambda p: smin(self.trunk(p) - T2, S.at(p)[0] - (2.34 + .62 * ramp(self.q('hips', p)[..., 1], .2, 2.2)) * HEMK, .6)        # its waist: what is worn under it, and the hips where they are broader

    def belt(p):
        d = around(p)
        return np.maximum(np.maximum(np.maximum(d - .24, -d - .8), self.trunk(p) - 1.9), np.abs(self.q('chest', p)[..., 2] - AP_BELT) - .74) * .75      # about the waist, and nowhere else its height is met
    self.add(L, 'ap_belt', 'chest', belt, 'strap', ((0, 0, AP_BELT), 6.6), free=True)
    hip = widen('hips', np.array((-4.0, .5, 22.0)))
    x_ = float(hip[0]) - .55
    self.add(L, 'ap_spike', 'hips', sdf.capsule((x_ - .05, .5, 22.0), (x_ - .35, .75, 17.4), .33), 'steel', ((x_ - .2, .6, 19.7), 3))
    self.add(L, 'ap_grip', 'hips', sdf.capsule((x_, .5, 24.0), (x_ - .06, .5, 22.0), .52), 'wood', ((x_, .5, 23.0), 1.7))
    return self


joined('ap_bib', 'ap_fall')
named('apron')


@paints('ap_bib', 'ap_fall', 'ap_strap', 'ap_belt')
def _(P):
    b, f, s, e = P.on('ap_bib'), P.on('ap_fall'), P.on('ap_strap'), P.on('ap_belt')
    x, y, z, ax = P.x, P.y, P.z, P.ax
    t, u = P.field('t'), P.field('u')
    a = b | f
    inside = f & (P.field('in') > .26)
    P.dark(inside, 1.8)
    f = f & ~inside
    n = P.fbm(.9, 9)
    P.dark(a, .8)
    P.shift += np.where(a, (n - .5) * 1.5, 0)                                        # hide: blotched, scuffed, burnt
    P.dark(a & (P.fbm(.35, 21) > .62), 1.0)
    P.light(a & (P.fbm(.5, 40) > .70), .8)
    edge = WIDE_(z) - ax
    P.light(b & (edge < .26), .9)                                                     # its edge worn pale, and a line of thread
    P.light(b & (np.abs(edge - .62) < .16) & (np.mod(z, .9) < .5), 1.5)
    P.dark(b & (z > 31.0) & (z < 31.3), 1.0)
    w = P.field('w', .5)
    P.dark(f & (w < .10) & (t > .16), 1.0)
    P.light(f & (w > .88) & (t > .22), .5)
    side = SIDE_(t) - np.abs(u)
    P.light(f & (side < .075), .9)
    P.light(f & (np.abs(side - .20) < .05) & (np.mod(t * 12.2, .9) < .5), 1.3)
    P.light(f & (t > .955), .8)
    px, pz = np.abs(u) * 3.5, (t - .40) * 12.2                                       # the pocket, sewn in the middle
    pocket = f & (px < 2.3) & (np.abs(pz) < 1.9)
    P.dark(pocket & (px > 2.02), 1.3)
    P.dark(pocket & (pz > 1.62), 1.3)
    P.dark(pocket & (np.abs(pz + 1.72) < .19), 1.8)
    P.light(pocket & (np.abs(pz + 1.36) < .17), 1.0)
    P.dark(a & (z > AP_BELT - 1.25) & (z < AP_BELT + 1.15), .8)                        # what the belt presses in
    P.light(s & (np.abs(np.abs(P.n[..., 0])) < 2) & (np.mod(z, .9) < .42) & (P.fbm(.6, 3) > .5), .7)
    P.light(e & (z > AP_BELT + .34), .9)
    P.dark(e & (z < AP_BELT - .44), .8)


LEAD_ = dict(A=look.METAL[4], a=look.SOOT[7], b=look.METAL[3], m=look.SOOT[5], d=look.SOOT[4], c=look.SOOT[2])
SEAL_ = ('.Aab.', 'Aammb', 'amdmb', 'bmmmd', '.bdd.')
PAGE_ = ('llpq', 'lttq', 'lppq', 'lttq', 'lppq', 'lttq', 'lppq', 'ltpq', '.pqq')
PLATE_ = ('AAAAAAB', 'ADDDDDb', 'ADgGgDb', 'ADGggDb', 'ADDDDDb', 'Bnbnbnb', 'bbbbbbd')
BUCKLE_ = ('AAAAAb', 'AddddB', 'AdAAAB', 'AddddB', 'bBBBBd')
BR, PG = look.GILT, look.MATERIALS['page'].ramp


@ends('apron')
def _(E):
    """What is told by single texels, each laid where the leather is on this body: the page and its seal, the number plate, the buckle."""
    soft_ink(E, 'ap_bib', 'ap_fall', steps=LTHR)
    shut(E, tone=LTHR[0])
    if E.facing == 'n':                                                         # its front edge past a stout belly, with daylight before the smock: out of the picture
        lab, n = marks.pieces_of(E.img[..., 3] > 0)
        sheet = [i for i, q in enumerate(E.frame.names) if q.split('#')[0] in ('ap_fall', 'ap_bib')]
        holds = set(np.unique(lab[E.frame.hit & ~np.isin(E.frame.part, sheet)]))
        off = ~np.isin(lab, sorted(holds | {0}))
        E.img[off], E.nrm[off], E.glow[off] = 0, 0, False
    if E.seen('chest', (0, 1, 0)) > .25:
        face = E.facing in ('s',)
        at = on_face(E, ('ap_bib',), 1.45, 28.9)
        if at:
            E.stamp(at, PAGE_ if face else tuple(r[:2] + r[3:] for r in PAGE_), dict(l=PG[6 if len(PG) > 6 else -1], p=PG[-2], q=PG[-3], t=PG[1]))
            E.stamp((at[0] + (0 if face else 0), at[1] - 4), ('Ab',), dict(A=BR[6], b=BR[3]))            # the pin that holds it
        at = on_face(E, ('ap_bib',), -1.35, 28.9)
        if at:
            E.stamp(at, PLATE_ if face else tuple(r[:5] + r[6:] for r in PLATE_), dict(A=BR[5], B=BR[4], b=BR[3], d=BR[1], D=BR[1], n=BR[1], g=look.PHOS[3], G=look.PHOS[5]))
        at = on_face(E, ('ap_belt',), 0, AP_BELT)
        if at:
            E.stamp(at, BUCKLE_, dict(A=BR[6], B=BR[4], b=BR[3], d=LTHR[0]))
        by = on_face(E, ('ap_fall', 'ap_belt'), 1.75, AP_BELT - 1.9)                              # the seal the works pays by, on a cord from the belt
        if at and by and abs(by[0] - at[0]) + abs(by[1] - at[1]) < 16:
            E.stamp((by[0], by[1] - 3), ('t', 't'), dict(t=LTHR[0]))
            E.stamp(by, SEAL_, LEAD_)
