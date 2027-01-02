"""Bare arms and their hands, and the two sleeves: one rolled at the elbow, one long with its cuff turned back. A hand is open where
it has nothing to hold (`pose.free`) and shut on what it holds; a sleeve creases where the elbow bends it."""
from cloth import *


def open_axes(self, s, d):
    """An open hand's own (down it, across it to the thumb, out of its back, ...), at rest: its palm lies to the body wherever the arm takes it,
    and it droops from the wrist as far as its forearm is lifted."""
    b, m = self.b, np.array(self.b.own[f'fore{s}'].m)
    at = b.own_at(f'fore{s}', b.fist(s))
    q = np.array(b.own['chest'].back(np.array([at], float))[0])
    if q[2] < 22.5:
        q = np.array(b.own['hips'].back(np.array([at], float))[0])
    out = np.array(unit((q[0], .92 * (q[1] + .4), 0.0)))                     # away from the middle of the body, where the hand is
    dw = exact.by(m, np.array(d))
    down = float(exact.arccos(np.clip(-dw[2], -1, 1)))
    out = out * TURNS + np.array((float(s), 0.0, 0.0)) * (1 - TURNS) + np.array((0.0, AHEAD * min(max((1.0 - down) / .5, 0.0), 1.0) * (abs(q[0]) > 3.6), 0.0))      # hanging, its back is half ahead
    out = exact.by(np.array(b.own['hips' if q[2] < 22.5 else 'chest'].m), np.array(unit(out)))
    if abs(b.pose.lean) < 1:                                                 # nobody's hand hangs who lies on their back
        lifted = float(exact.arccos(np.clip(-dw[2], -1, 1)))
        k = min(DROOP * lifted, .62) / max(lifted, 1e-6)
        dw = np.array(unit(dw * (1 - k) + np.array((0.0, 0.0, -1.0)) * k))
    o = np.array(unit(out - (exact.by(out, dw)) * dw))
    n = s * np.cross(o, dw)
    back = lambda v: tuple(float(x) for x in exact.by(m.T, v))
    return back(dw), back(n), back(o), .30 * (abs(q[0]) < 3.6 and q[2] > 21)          # and how far off the body it lies: over the cloth, where it is before it


DROOP, TURNS, AHEAD = .60, .85, .75


def hand(self, s, L='limb', part='hd', mat='skin'):
    """A palm, four fingers and a thumb. The palm faces the body; `d` runs down the hand, `n` ahead across it, `o` out of its back."""
    b, g = f'fore{s}', 'hand'
    e, w, f, d, n = self.limb_axes(s)
    n = tuple(-v for v in n) if n[1] < 0 else n                           # the thumb's side is ahead
    o = (float(s), 0.0, 0.0)
    if self.b.pose.free and len(self.b.pose.hands.get(s) or ()) < 3:       # a pose may say itself where a palm lies
        d, n, o, off = open_axes(self, s, d)
        w = plus(w, times(o, off))
    at = lambda a, c, k=0.0: plus(plus(plus(w, times(d, a)), times(n, c)), times(o, k))
    if self.b.pose.free:
        self.add(L, part, b, cornered(at(1.00, .02, -.04), (.42, .82, .92), .3, (o, n, d)), mat, (at(1.0, 0), 1.7), g, .42)
        self.add(L, part, b, sdf.capsule(at(-.10, 0), at(.75, .05), .58), mat, (at(.4, 0), 1.3), g, .3)
        for i, (c, l) in enumerate(((.66, 1.45), (.24, 1.70), (-.20, 1.60), (-.62, 1.22))):
            r = .245 - .012 * i
            k0, k1, k2 = at(1.62, c, 0), at(1.62 + l * .55, c * 1.04, -.10), at(1.62 + l, c * 1.0, -.42)
            self.add(L, f'{part}{i % 2}', b, sdf.capsule(k0, k1, r), mat, (mix(k0, k1, .5), 1.1), g, .10)
            self.add(L, f'{part}{i % 2}', b, sdf.capsule(k1, k2, r * .92), mat, (mix(k1, k2, .5), 1.1), g, .10)
        t0, t1, t2 = at(.30, .55, -.1), at(1.12, 1.22, -.34), at(1.86, 1.34, -.52)
        self.add(L, part + 't', b, sdf.capsule(t0, t1, .31), mat, (mix(t0, t1, .5), 1.1), g, .2)
        self.add(L, part + 't', b, sdf.capsule(t1, t2, .24), mat, (mix(t1, t2, .5), .9), g, .1)
    else:
        self.add(L, part, b, cornered(plus(f, times(d, -.22)), (.60, .98, .84), .42, (o, n, d)), mat, (f, 2.0), g, .3)
        self.add(L, part, b, sdf.capsule(at(-.10, 0), at(.7, 0), .60), mat, (at(.3, 0), 1.3), g, .4)
        for i, c in enumerate((.78, .27, -.24, -.72)):                  # each finger over whatever is in it
            r = .33 - .015 * i
            a0, a1, a2 = plus(plus(f, times(n, c)), plus(times(d, .35), times(o, .62))), plus(plus(f, times(n, c)), plus(times(d, .92), times(o, .12))), plus(plus(f, times(n, c)), plus(times(d, .52), times(o, -.62)))
            self.add(L, f'{part}{i % 2}', b, sdf.capsule(a0, a1, r), mat, (mix(a0, a1, .5), 1.1), g, .08)
            self.add(L, f'{part}{i % 2}', b, sdf.capsule(a1, a2, r), mat, (mix(a1, a2, .5), 1.1), g, .08)
        t0, t1 = plus(plus(w, times(d, .35)), plus(times(n, .85), times(o, -.35))), plus(plus(f, times(d, .42)), plus(times(n, .98), times(o, -.85)))
        self.add(L, part + 't', b, sdf.capsule(t0, t1, .34), mat, (mix(t0, t1, .5), 1.3), g, .15)
    return self


def forearm(q, s):
    """Full below the elbow, narrow and flat at the wrist."""
    e, w = np.array(ELBOW[s]), np.array(WRIST[s])
    ab = w - e
    t = clamp(exact.by(q - e, ab) / (exact.by(ab, ab)))
    r = exact.interp(t, [0, .18, .42, .75, 1.0], [1.00, 1.10, .98, .66, .51])
    c = (q - e - t[..., None] * ab) / np.array((1.0, 1.0 + .0, 1.0))
    c[..., 0] = c[..., 0] * (1 + .22 * ramp(t, .5, 1.0))
    return (ln(c) - r) * .85


@draws(Person, 'arm_flesh')
def arm_flesh(self, s, cuffed):
    L, b = 'limb', f'fore{s}'
    e, w, *_ = self.limb_axes(s)
    lo = .60 if cuffed else 0.0
    def arm(q):
        t = exact.by(q - np.array(e), np.array(minus(w, e))) / exact.sq(FORE)
        return np.maximum(forearm(q, s), (lo - t) * 4.0) if cuffed else forearm(q, s)
    self.add(L, 'hd', b, arm, 'skin', (mix(e, w, .5), 4.2), 'hand', .3)
    bent = bend_of(self, s)
    FIELD[self.parts[-1].name] = {'bent': lambda p: np.full(p.shape[:-1], float(bent > .25))}
    return hand(self, s)


Person.open_axes_ = open_axes                                                 # an iron hand lies as one of flesh does


for k_ in ('arm_flesh_r', 'arm_flesh_l', 'hand_flesh_r', 'hand_flesh_l'):
    named(k_)
joined('hd', 'hd0', 'hd1', 'hdt')


@paints('hd', 'hd0', 'hd1', 'hdt')
def _(P):
    P.dark(P.on('hd1'), 1.15)                                                  # every other finger a step down
    P.light(P.on('hd0'), .35)
    on = P.on('hd', 'hd0', 'hd1', 'hdt')
    P.dark(on & (P.fbm(.7, 5) > .64) & (P.z < 24.5), .8)                      # the works' dirt in the skin
    if P.frame.piece.startswith(('arm_', 'hand_')):                           # and the shade under the sleeve it comes out of
        s = np.where(P.x > 0, 1.0, -1.0)[..., None]
        e, w = np.array(ELBOW[1]) * np.concatenate([s, 0 * s + 1, 0 * s + 1], -1), np.array(WRIST[1]) * np.concatenate([s, 0 * s + 1, 0 * s + 1], -1)
        t = exact.total((P.r - e) * (w - e), -1) / exact.sq(FORE)
        P.dark(P.on('hd') & (t < (.95 if P.frame.piece.startswith('hand_') else .20 - .16 * P.field('bent'))), 1.3)


# ---- sleeves
def bend_of(self, s):
    """How far an elbow is shut, 0 straight to 1."""
    b = self.b
    sh, el, wr = (np.array(v) for v in (b.own_at('chest', SHOULDER[s]), b.own_at(f'fore{s}', ELBOW[s]), b.own_at(f'fore{s}', WRIST[s])))
    c = float(exact.by(el - sh, wr - el) / max(exact.length(el - sh) * exact.length(wr - el), 1e-9))
    return min(max((1 - c) / 1.4, 0.0), 1.0)


def round_arm(self, s, p, k):
    """How far round the arm, 0 its outer side, plus to where the elbow shuts."""
    q = np.where((k < 1)[..., None], self.q(f'up{s}', p), self.q(f'fore{s}', p))
    up = np.array(SHOULDER[s]) + np.minimum(k, 1)[..., None] * np.array(minus(ELBOW[s], SHOULDER[s])) + np.maximum(k - 1, 0)[..., None] * np.array(minus(WRIST[s], ELBOW[s]))
    d = q - up
    return exact.angle(d[..., 1], d[..., 0] * s)


PIT = 1.75                                                                 # where the elbow shuts: ahead, and a little to the body


def crease(self, s, p, k, bent):
    """(folds, 1 on a ridge to -1 in a valley, how much of them): they fan out from the crook of the elbow, all unlike, the deeper the more it is bent."""
    a = np.mod(round_arm(self, s, p, k) - PIT + np.pi, 2 * np.pi) - np.pi
    x, y = np.abs(a) * 1.5, (k - 1.0) * 5.6
    r = exact.hypot(x, y)
    f = exact.angle(y, x + .25)
    v = exact.cos(7.2 * f + .9 * exact.sin(1.7 * f + s) + .35 * r)
    return v, exact.exp(-exact.sq((r - 1.5) / 1.55)) * (.30 + .70 * bent)


def measures(self, s, bent):
    k = lambda p: self.along(s, p)
    return {'k': k, 'a': lambda p: round_arm(self, s, p, k(p)), 'f': lambda p: crease(self, s, p, k(p), bent)[0], 'm': lambda p: crease(self, s, p, k(p), bent)[1]}


def folded(self, s, p, k, bent):
    v, m = crease(self, s, p, k, bent)
    return .30 * m * (v - .25)


def rolled_upper(self, s):
    L, bent = 'arm', bend_of(self, s)
    c = ((5.3 * s, -.6, 28.6), 6.0)
    def sleeve(p):
        k = self.along(s, p)
        t = .40 + .20 * ramp(k, .25, .85) + folded(self, s, p, k, bent) * np.sqrt(FOLDK)
        return np.maximum(np.maximum(self.arm(s, p) - t, (k - 1.0) * 5.6), -9 - k) * .8
    self.add(L, 'sl_up', f'up{s}', sleeve, 'cloth', c, 'sl', .15, free=True)
    FIELD[self.parts[-1].name] = measures(self, s, bent)
    def roll(p):                                                          # two turns of it, one lying on the other
        k = self.along(s, p)
        d = self.arm(s, p)
        turn = lambda k0, out, r: exact.hypot(np.maximum(np.abs((k - k0) * 5.6) - .16, 0), d - out) - r
        return np.minimum(turn(.88, .56, .34), turn(1.02, .66, .40)) * .8
    self.add(L, 'sl_roll', f'up{s}', roll, 'cloth', c, free=True)
    FIELD[self.parts[-1].name] = measures(self, s, bent)
    return self


def coat_upper(self, s):
    L, bent = 'arm', bend_of(self, s)
    def sleeve(p):
        k = self.along(s, p)
        t = .50 + .06 * ramp(k, .3, .9) + folded(self, s, p, k, bent) * np.sqrt(FOLDK)
        return np.maximum(self.arm(s, p) - t, (k - 1.05) * 5.6) * .8
    self.add(L, 'sc_up', f'up{s}', sleeve, 'cloth', ((5.3 * s, -.6, 28.6), 6.0), free=True)
    FIELD[self.parts[-1].name] = measures(self, s, bent)
    return self


CUFF, MOUTH = 1.32, 1.80


def coat_lower(self, s, L='arm'):
    """From the elbow to a deep cuff, turned back, buttoned, and wider at its mouth than the hand that comes out of it."""
    bent = bend_of(self, s)
    def sleeve(p):
        k = self.along(s, p)
        t = .54 + .10 * ramp(k, 1.0, 1.5) + folded(self, s, p, k, bent) * np.sqrt(FOLDK)
        return np.maximum(self.fore[s](self.q(f'fore{s}', p)) - t, (k - MOUTH + .10) * 5.6) * .8              # round at the elbow
    self.add(L, 'sc_low', f'fore{s}', sleeve, 'cloth', ((5.7 * s, .1, 22.8), 5.6), free=True)
    FIELD[self.parts[-1].name] = measures(self, s, bent)
    def cuff(p):
        k = self.along(s, p)
        t = 1.06 + .42 * ramp(k, CUFF, MOUTH)
        return np.maximum(np.maximum(np.abs(self.arm(s, p) - t + .24) - .24, (k - MOUTH) * 5.6), (CUFF - k) * 5.6) * .75
    self.add(L, 'sc_cuff', f'fore{s}', cuff, 'cloth', ((5.8 * s, .3, 21.6), 4.4), free=True)
    FIELD[self.parts[-1].name] = measures(self, s, bent)
    self.add(L, 'sc_in', f'fore{s}', lambda p: np.maximum(np.maximum(self.arm(s, p) - 1.05, (self.along(s, p) - MOUTH + .08) * 5.6), (1.50 - self.along(s, p)) * 5.6) * .8, 'ink', ((5.8 * s, .3, 21.4), 3.6), free=True)
    return self


joined('sl_up', 'sl_roll')
joined('sc_low', 'sc_cuff')


@paints('sl_up', 'sl_roll', 'sc_up', 'sc_low', 'sc_cuff')
def _(P):
    up, roll, cuff = P.on('sl_up', 'sc_up', 'sc_low'), P.on('sl_roll'), P.on('sc_cuff')
    k, a, f, m = P.field('k'), P.field('a'), P.field('f'), P.field('m')
    P.shift += np.where(up, (P.fbm(.5, 3) - .5) * .5, 0)
    P.dark(up & (m > .26) & (f < -.50), 1.0)                                                     # the folds at the elbow
    P.dark(up & (m > .55) & (f < -.72), .7)
    P.light(up & (m > .30) & (f > .62), .7)
    seam = P.on('sl_up', 'sc_up') & (np.abs(P.ax - 4.45 + .16 * np.maximum(31.6 - P.z, 0)) < .15)      # let in at the shoulder, and sewn
    P.dark(seam & (P.z > 28.4), 1.1)
    # two turns of a rolled sleeve, the line between them, what they press into the cloth over them
    P.light(roll, .35)
    P.dark(roll & (np.abs(k - .952) < .020), 2.0)
    P.light(roll & (np.abs(k - .85) < .022), .7)
    P.light(roll & (np.abs(k - .99) < .022), .8)
    P.dark(roll & (k > 1.065), 1.3)
    P.dark(P.on('sl_up') & (k > .775) & (k < .84), 1.1)
    # a cuff turned back: its upper edge stands off the sleeve and shades it, its mouth worn pale; slit behind, for two buttons
    P.dark(P.on('sc_low') & (k > CUFF - .085), 1.5)
    P.light(cuff & (k < CUFF + .055), .9)
    P.light(cuff & (k > MOUTH - .05), .9)
    P.dark(cuff & (k > MOUTH - .15) & (k <= MOUTH - .05) & (P.fbm(1.1, 9) > .5), .8)
    P.dark(cuff & (np.abs(a + .62) < .10) & (k > CUFF + .055), 1.6)
    # a patch on the elbow, sewn round
    u, v = np.mod(a - PIT + 2 * np.pi, 2 * np.pi) - np.pi, (k - 1.0) * 5.6
    r = exact.raised(exact.raised(np.abs(u * 1.5 / .98), 3.2) + exact.raised(np.abs((v + .15) / 1.62), 3.2), 1 / 3.2)              # oblong, its corners cut: a round one was a disc from behind
    on = P.on('sc_up', 'sc_low')
    P.dark(on & (r < 1.0), .55)
    P.dark(on & (r >= .84) & (r < 1.06) & ((v < -.6) | (u > .1)), 1.0)                              # its seam where it is in shade
    P.light(on & (np.abs(u * 1.5) < .5) & (np.abs(v - .1) < .8), .5)                               # rubbed pale over the bone


SIGN = ('.aaaaa.', 'a.....a', '.......', '.a.a.a.', '.a.a.a.', '.a.a.a.')            # the parish's: three bars under half a ring, the same whichever way about it is seen


def on_sleeve(E):
    """The parish's sign on the outer arm; a cuff's two buttons; no ink where one half of a sleeve goes on into the other."""
    light = {'a': look.CLOTH[5], 'b': look.CLOTH[4], 'c': look.CLOTH[3], 'd': look.CLOTH[0]}
    if E.piece.startswith('upr_rolled'):
        at = E.find('sl_up', k=(.42, 5.6), a=(.10, 1.6))
        if at and at[1] > .62:
            E.stamp(at[0], SIGN, light)
    if not E.piece.startswith('cuff_coat'):
        return
    for k in (1.54, 1.70):
        at = E.find('sc_cuff', k=(k, 5.6), a=(-.22, 1.6))
        if at and at[1] > .45:
            E.stamp(at[0], ('ab', 'bd'), light, middle=(.5, .5))
    fr = E.frame
    i = [i for i, n in enumerate(fr.names) if n.split('#')[0] == 'sc_low']
    own = fr.hit & np.isin(fr.part, i)
    if not own.any():
        return
    full = fr.names[i[0]]
    kk = np.full(own.shape, 9.0)
    kk[own] = FIELD[full]['k'](fr.point[own])
    line = np.array([int(marks.OUT[i:i + 2], 16) for i in (1, 3, 5)])
    ink_ = (exact.total(np.abs(E.img[..., :3].astype(int) - line), -1) == 0) & (E.img[..., 3] > 0)
    s = 1 if E.piece.endswith('_r') else -1
    bent = bend_of(E.s, s)
    pad = np.pad(kk, 1, constant_values=9.0)
    low = np.min([pad[1 + dy:pad.shape[0] - 1 + dy, 1 + dx:pad.shape[1] - 1 + dx] for dy in (-1, 0, 1) for dx in (-1, 0, 1)], 0)
    behind = np.isin(fr.part, [i for i, n in enumerate(fr.names) if n.split('#')[0] == 'u arm']) & fr.hit
    join, mine = ink_ & (low < 1.10) & behind, ink_ & own & (kk < 1.16)
    if bent < .30:
        E.img[join], E.nrm[join] = 0, 0
        for y, x in zip(*np.nonzero(mine)):                              # what is beside it goes on through it
            box = slice(max(y - 1, 0), y + 3), slice(max(x - 1, 0), x + 2)
            near = E.img[box][own[box] & ~ink_[box]]
            if len(near):
                tones, n = np.unique(near, axis=0, return_counts=True)
                E.img[y, x] = tones[n.argmax()]
    else:
        E.img[join | mine, :3] = [int(look.CLOTH[0][i:i + 2], 16) for i in (1, 3, 5)]


for d_ in 'rl':
    for k_ in ('upr_rolled', 'cuff_coat'):
        ends(f'{k_}_{d_}')(on_sleeve)


def upper_(self, cut_, s):
    return rolled_upper(self, s) if cut_ == 'rolled' else coat_upper(self, s)


def stand_in_(self, s, what):
    """What an arm's other half looks like to the half that is drawn."""
    L, was = 'under', len(self.parts)
    if what == 'upper':
        if any(q.name.startswith('sc_low') for q in self.parts):              # a long sleeve goes on below the elbow, no line where it does
            self.add(L, 'u arm', f'up{s}', lambda p: self.sleeve(s, p, .50, 1.0), 'cloth', ((5.3 * s, -.6, 28.6), 6.0), free=True)
        else:
            self.add(L, 'u arm', f'up{s}', lambda p: self.sleeve(s, p, .58, 1.08), 'cloth', ((5.3 * s, -.6, 28.6), 6.0), free=True)
    elif what == 'cuff':
        coat_lower(self, s, L)
    elif what == 'hand':
        hand(self, s, L, 'uh')
    return self


Person.upper_arm, Person.long_sleeve, Person.stand_in = upper_, coat_lower, stand_in_
for d_ in 'rl':
    for k_ in (f'upr_rolled_{d_}', f'upr_coat_{d_}', f'cuff_coat_{d_}', f'hand_iron_{d_}', f'hand_hook_{d_}'):
        named(k_)
