"""An iron forearm: a square casing, two rods beneath it, an iron hand. It begins under a rolled sleeve; a
strap about the upper arm holds it on; its fingers are apart and its thumb stands off, open where it holds nothing and shut on what it holds. What drives it burns low
in the casing and shows through three short slits on every side; a small gauge to one side of the wrist says how hot, and two iron hoses run past the rods on the outside."""
import exact
from lib_arms import *
leans('bare_arm')
LIT = {'d': look.AMBER[1], 'l': look.AMBER[2], 'L': look.AMBER[3]}
PLATE = {'p': look.METAL[5], 'q': look.METAL[3], 'k': look.METAL[0]}
CASE = ([.12, .24, .31, .54], [1.10, 1.44, 1.48, 1.34])                       # half as wide as it is, by how far down the forearm: a cup's mouth, then a box


@draws(Person, 'arm_iron')
def arm_iron(self, s, cuffed):
    L, b = 'limb', f'fore{s}'
    e, w, f, d, n = self.limb_axes(s)

    def box_(r_of, lo, hi, cut_=.36):
        """A square bar down the forearm with its corners off."""
        def dist(q):
            t, o, h = on_arm(q, s)
            r = r_of(t)
            ax, ay = np.abs(o), np.abs(h)
            return np.maximum(np.maximum(np.maximum(ax, ay) - r, (ax + ay) * .7071 - r * (1.414 - cut_ * .7)), np.maximum(lo - t, t - hi) * FORE) * .82
        return dist
    look_ = exact.by(np.array(self.b.seg[b].m).T, np.array(sdf.TOWARD))               # toward whoever looks, at rest

    def facing_(d_):
        """Square to `d_`, as near to the eye as that allows."""
        d_ = np.array(d_)
        v = look_ - d_ * (exact.by(look_, d_))
        k_ = exact.length(v)
        return v / k_ if k_ > .12 else np.array((float(s), 0.0, 0.0)) - d_ * d_[0] * s
    if not cuffed:
        self.add(L, 'ir_neck', b, box_(lambda t: exact.interp(t, [-.12, .16], [.80, .98]), -.12, .30), 'am_dull', (mix(e, w, .08), 1.9))
        self.add(L, 'ir_case', b, box_(lambda t: exact.interp(t, *CASE), .12, .54), 'am_iron', (mix(e, w, .33), 2.9))
        self.add(L, 'ir_ring', b, box_(lambda t: 0 * t + 1.47, .47, .56), 'am_iron', (mix(e, w, .515), 2.2))
        self.add(L, 'ir_core', b, box_(lambda t: 0 * t + .56, .45, 1.0), 'am_dull', (mix(e, w, .72), 2.4))
        n0 = tuple(float(v) for v in facing_(DOWN_ARM))
        c0 = shown_side(self, s, DOWN_ARM, (1.0 * s, -.35, .2))
        on_ = lambda t, x, h=0.0: plus(plus(mix(e, w, t), times(c0, x)), times(n0, h))
        for o in SIDES:                                                       # a rod to either side of what burns, from wherever it is seen
            self.add(L, 'ir_rod', b, sdf.capsule(on_(.5, .90 * o), on_(1.0, .76 * o), .33), 'am_bright', (on_(.75, .8 * o), 2.0))
        for x, h, t0 in ((1.62, .10, .44), (1.22, .55, .46)):
            way = [on_(t0, x - .30, h), on_(t0 + .12, x, h), on_(.78, x - .04, h), on_(.93, x - .55, h), on_(1.02, x - .80, h)]
            self.add(L, 'ir_hose', b, bent(way, [.27] * 5), 'am_dull', (on_(.72, x - .2, h), 2.3))

        def strap(p):
            k = self.along(s, p)
            return np.maximum(self.arm(s, p) - .86, (np.abs(k - .60) - .075) * 5.9) * .8
        self.add(L, 'ir_strap', f'up{s}', strap, 'am_hide', (mix(SHOULDER[s], e, .60), 2.9), free=True)
    # the hand: as one of flesh lies, a size larger
    n = tuple(-v for v in n) if n[1] < 0 else n
    o = (float(s), 0.0, 0.0)
    free = self.b.pose.free
    if free and len(self.b.pose.hands.get(s) or ()) < 3:
        d, n, o, off = self.open_axes_(s, d)
        w = plus(w, times(o, off))
    at = lambda a, c, k=0.0: plus(plus(plus(w, times(d, a)), times(n, c)), times(o, k))
    self.add(L, 'ir_wrist', b, cornered(at(0, 0), (.80, .86, .36), .12, (o, n, d)), 'am_bright', (at(0, 0), 1.5))
    v = tuple(float(k) for k in facing_(d))                                   # the gauge: it looks at whoever does
    side = np.cross(v, d) * (1 if np.cross(v, d)[0] * s > 0 else -1) * (0.0 if cuffed else .46)      # to the outer side
    g_ = lambda k: plus(plus(at(.80 if cuffed else -.02, 0), times(v, k)), tuple(side))          # on the back of the hand where a coat's cuff would hide it
    self.add(L, 'ir_gauge', b, sdf.cylinder(g_(.50), g_(1.10), .72, .08), 'am_dull', (g_(.8), 1.1))
    FIELD[self.parts[-1].name] = {'in': lambda p: ln(self.q(b, p) - np.array(g_(1.10)))}
    if free:
        self.add(L, 'ir_palm', b, cornered(at(1.05, .02, -.04), (.56, 1.06, .84), .14, (o, n, d)), 'am_iron', (at(1.0, 0), 1.9))
        for i, (c, l) in enumerate(((.92, 1.55), (.30, 1.85), (-.32, 1.75), (-.92, 1.35))):
            k0, k1, k2 = at(1.70, c * .88, 0), at(1.70 + l * .55, c * 1.10, -.12), at(1.70 + l, c * 1.12, -.55)
            self.add(L, f'ir_f{i % 2}', b, sdf.capsule(k0, k1, .315), 'am_iron', (mix(k0, k1, .5), 1.2))
            self.add(L, f'ir_f{i % 2}', b, sdf.capsule(k1, k2, .29), 'am_iron', (mix(k1, k2, .5), 1.2))
        self.add(L, 'ir_knuck', b, sdf.capsule(at(1.62, .84, .26), at(1.62, -.84, .26), .30), 'am_bright', (at(1.62, 0, .26), 1.3))
        t0, t1, t2 = at(.35, .85, -.1), at(1.15, 1.72, -.36), at(1.95, 1.95, -.55)
    else:
        self.add(L, 'ir_palm', b, cornered(plus(f, times(d, -.24)), (.70, 1.12, .82), .16, (o, n, d)), 'am_iron', (f, 2.1))
        for i, c in enumerate((.92, .31, -.30, -.90)):                        # each finger over whatever is in it
            c_ = plus(f, times(n, c))
            a0, a1, a2 = plus(c_, plus(times(d, .35), times(o, .70))), plus(c_, plus(times(d, 1.00), times(o, .14))), plus(c_, plus(times(d, .58), times(o, -.68)))
            self.add(L, f'ir_f{i % 2}', b, sdf.capsule(a0, a1, .36), 'am_iron', (mix(a0, a1, .5), 1.2))
            self.add(L, f'ir_f{i % 2}', b, sdf.capsule(a1, a2, .35), 'am_iron', (mix(a1, a2, .5), 1.2))
        k_ = plus(f, plus(times(d, .42), times(o, .72)))
        self.add(L, 'ir_knuck', b, sdf.capsule(plus(k_, times(n, .92)), plus(k_, times(n, -.92)), .34), 'am_bright', (k_, 1.4))
        t0, t1 = plus(plus(w, times(d, .35)), plus(times(n, 1.0), times(o, -.35))), plus(plus(f, times(d, .30)), plus(times(n, 1.18), times(o, -.80)))
        t2 = plus(t1, times(d, .5))
    self.add(L, 'ir_thumb', b, sdf.capsule(t0, t1, .36), 'am_iron', (mix(t0, t1, .5), 1.4))
    self.add(L, 'ir_thumb', b, sdf.capsule(t1, t2, .30), 'am_iron', (mix(t1, t2, .5), 1.2))
    return self


joined('ir_palm', 'ir_f0', 'ir_f1', 'ir_thumb', 'ir_knuck')


@paints('ir_neck', 'ir_case', 'ir_ring', 'ir_core', 'ir_rod', 'ir_wrist', 'ir_palm', 'ir_f0', 'ir_f1', 'ir_thumb', 'ir_strap')
def _(P):
    case, ring, rod, wrist, palm, f0, f1, thumb, strap = (P.on('ir_' + n) for n in ('case', 'ring', 'rod', 'wrist', 'palm', 'f0', 'f1', 'thumb', 'strap'))
    t, o, h = on_arm(P.r)
    iron_on(P, case, .80, rough=.25)
    iron_on(P, ring | wrist, .86, rough=.1)
    P.light(ring, .5)
    iron_on(P, palm | thumb, .9, rough=.15)
    P.light(P.on('ir_knuck'), .8)
    hose = P.on('ir_hose')                                                    # the hoses: wound with cord, a clamp at either end
    P.shift += np.where(hose, .4 + .9 * np.sign(exact.sin(t * 34.0)), 0)
    P.as_(hose & ((t < .52) | (t > .92)), 'am_bright')
    P.dark(f1, 1.0)                                                           # every other finger a step down
    P.light(f0 | thumb, .5)
    P.dark(case & (t < .17), .9)                                              # in the sleeve's shade
    P.dark(strap, 1.3)                                                        # dark leather: a paler one was taken for skin
    P.shift += np.where(strap, (P.fbm(.8, 5) - .5) * 1.0, 0)


@ends('arm_iron_r', 'arm_iron_l')
def _(E):
    s = 1 if E.piece.endswith('_r') else -1
    on = where_is(E, 'ir_case')
    for n in ((1.0 * s, 0, 0), (-1.0 * s, 0, 0), AHEAD, tuple(-v for v in AHEAD)):      # a bolt at each corner of whatever side of the casing is seen
        if E.seen(f'fore{s}', n) > .55:
            across = np.array(AHEAD if n[0] else (1.0, 0, 0))
            face = lambda t, k: E.texel(f'fore{s}', tuple(np.array(spot_on(s, t)) + np.array(n) * 1.45 + across * k))
            for t in (.21, .42):
                for k in (-1.08, 1.08):
                    E.stamp(face(t, k), ('p', 'k'), PLATE, on=on)
            (x, y), (x1, y1) = face(.31, 0), face(.45, 0)                     # three short slits across it, a dark texel between, however the arm lies
            u, v = x1 - x, y1 - y
            k = max(abs(u), abs(v), 1e-6)
            u, v, flat = u / k, v / k, abs(v) >= abs(u)
            for i in range(-2, 3):
                for j in (-2, -1, 0, 1, 2):
                    c = (PLATE['k'] if abs(j) < 2 and i in (-1, 1) else None) if i % 2 else 'lLl'[j + 1] if abs(j) < 2 and not i else 'dld'[j + 1] if abs(j) < 2 else PLATE['k']
                    if c:
                        E.put(np.floor(x + u * i) + (j if flat else 0), np.floor(y + v * i) + (0 if flat else j), LIT.get(c, c), on)
            break
    dial(E)
    at = mix(SHOULDER[s], ELBOW[s], .60)                                      # the strap's buckle
    for a in (65, -50):
        n = (math.cos(math.radians(a)) * s, math.sin(math.radians(a)), 0.0)
        if E.seen(f'up{s}', n) > .5:
            E.stamp(E.texel(f'up{s}', plus(at, times(n, 2.2))), ('lll', 'l.k', 'lll'), {'l': look.METAL[5], 'k': HIDE[0]}, on=where_is(E, 'ir_strap'))
            break


@ends('hand_iron_r', 'hand_iron_l')
def dial(E):
    """The gauge's face: a dim needle in a dark ring."""
    at = E.find('ir_gauge', **{'in': (0.0, 1.0)})
    if at:
        x, y = at[0]
        E.stamp((x, y), ('.pp.', 'pqdk', 'qdlk', '.kk.'), {**PLATE, **LIT}, on=where_is(E, 'ir_gauge', 'ir_wrist', 'ir_palm'))
    for c in LIT.values():                                                    # no dye reaches what is lit
        E.glow |= E.set & (E.img[..., :3] == [int(c[i:i + 2], 16) for i in (1, 3, 5)]).all(-1)
