"""The sign, a priest's staff: an iron pole wound with cable, and on it a gilt eagle as on a standard, its wings held straight out to both sides with their feathers hanging from them in a
row, its one head turned a little, with a great hooked beak: it stands up straight off the staff's end, in line with it, whatever the staff does: levelled, it points where that points. Under its perch is the parish's sign, three pipes under a half ring, on a drum that shows it to every side, and a lit glass at
the sign's foot. The eagle turns about the staff like a weathercock and never leans from it. Its wings are laid on texel by texel, for the way they are
turned, so that a feather is a feather. `a` along the staff, or up the eagle; `b` where that looks; `c` across."""
import exact
from hook import *
from arms import At
from lib_iron import tidy

F0, HEAD = 13.05, np.array((20.55, .62, 0))                                 # what it stands on, and where its head is
BALL = 12.30                                                              # the middle of its perch
D0, D1, DR = 7.15, 11.65, 1.80                                             # the drum
made(goldleaf=M(GILT, 1.6, 5.6, .03, 2.0, gloss=1.3), goldwing=M(GILT, 1.3, 5.2, .03, 2.0, gloss=1.0))
TO_US, ACROSS = np.array(sdf.TOWARD), np.array(sdf.RIGHT)
# For whoever looks from ahead round to behind: how far the staff leans out and ahead by their foot; and how the eagle is turned about the staff, degrees: how far from them to their right, and
# how far its head is from that, the same way. So both its wings are seen, and neither comes near its bearer's head.
FROM, FOOT = (0, 26.6, 90, 153.4, 180), -31.4
LEANS = (.06, -.16), (.16, -.15), (.02, -.08), (.05, -.13), (.05, -.16)
ROUND = {'low': ((-16, -62), (-44, -40), (44, 40), (8, 62), (6, 62)), 'tool': ((16, 46), (14, 46), (12, 46), (8, 62), (6, 62)),
         'away': ((188, -70), (200, -70), (-35, -40), (5, -66), (8, -66))}
END_ON = .25                                                # pointed at whoever looks, or away from them, its length is seen as if it were no more so than this; it keeps the staff's line on the screen
UPRIGHT = 14                                                # leaning no more than this, degrees, its feathers hang plumb on the screen; past it they are turned with it
OUT_ = 8.0                                                  # how much farther out it is held, ready, by who faces us
ROOT, LONG = .7, 6.4                                       # a wing: from where, how far out
TOP_ = (0, .14, .34, .55, .80, .93, 1), (16.1, 16.5, 17.0, 17.3, 17.35, 17.15, 16.8)                                  # its arm, from the shoulder to the tip
FOOT_ = (0, .18, .42, .64, .78, .90, 1), (14.6, 14.0, 13.3, 13.05, 13.4, 14.4, 15.6)                               # how far down its feathers hang
RISE = 2.35                                                 # how much higher its shoulders are than the wings below are written for
FLAT = .2                                                   # how much of its slope on the screen a wing keeps that is turned from us: its wings are to look square to it
AWAY = 'chest', (-1.35, -5.0, 38.05), (-.15, -.02, .99), (0, -1, 0)
near = lambda w, v: float(exact.by(np.asarray(w.there(v), float), TO_US))


def frames(w):
    """The staff's own place, the eagle's on it, and how far its head is turned."""
    low = listing.HOLDS['X.low']
    a, b, _ = w.R
    face = exact.by(np.array(w.s.b.face.m).T, TO_US)
    i = int(np.argmin(np.abs(np.array(FROM) - abs(math.degrees(math.atan2(face[0], face[1]))))))
    of = 'away' if w.L.startswith('st_') else 'tool'
    if of == 'tool' and np.allclose(a, low.a, atol=1e-3):                     # it leans from the fist, and goes down through it by as much as that lifts it: its foot is on the ground
        of, at = 'low', float(exact.by(np.array(w.s.b.own_at('fore1', w.s.b.fist(1))) - w.o, a))
        a1 = np.array(unit(tuple(a + np.array((*LEANS[i], 0)))))
        slid = at + (FOOT * w.k[0] - at) * (1 - float(a[2] / a1[2]))
        w = At(w.s, w.L, w.into, w.out, tuple(w.o + a * at - a1 * slid), tuple(a1), tuple(b), w.k)
    holds = listing.HOLDS
    if of == 'tool' and i == 0 and any(n in holds and np.allclose(a, holds[n].a, atol=1e-3) for n in ('X.guard', 'X.guard^', 'X.guard-')):
        w = At(w.s, w.L, w.into, w.out, tuple(w.o + a * OUT_ * w.k[0]), tuple(a), tuple(b), w.k)      # held out at whoever looks it is held nearer its foot, so that the eagle is beside the face and not before it
    turn, head = (math.radians(v) for v in ROUND[of][i])
    o = np.asarray(w.there((BALL, 0, 0)), float)
    up = np.array(unit(tuple(np.asarray(w.there((BALL + 1, 0, 0)), float) - o)))
    to = float(exact.by(up, TO_US))
    if abs(to) > END_ON:
        flat = np.array(unit(tuple(up - TO_US * to)))
        up = flat * math.sqrt(1 - exact.sq(END_ON)) + TO_US * math.copysign(END_ON, to)
    ahead = np.array(unit(tuple(TO_US - up * float(exact.by(up, TO_US)))))                # square to the staff, and as far toward whoever looks as that lets it
    looks, same = math.cos(turn) * ahead + math.sin(turn) * np.cross(ahead, up), lambda p: p
    return w, At(w.s, w.L, same, same, tuple(o - up * BALL * w.k[0]), tuple(up), tuple(looks), w.k), -head


def crozier(w):
    w, e, turn = w.s.cz = frames(w)
    w.bar('w_pole', (-31.0, 0, 0), (D0 + .4, 0, 0), .48, 'iron')
    w.bar('w_foot', (-31.4, 0, 0), (-27.6, 0, 0), .5, 'dark', .8)
    for a in (-22.8, -12.6, -4.4):
        w.bar('w_ring', (a, 0, 0), (a + 1.0, 0, 0), .84, 'brass')
    w.bar('w_wrap', (-11.6, 0, 0), (-5.4, 0, 0), .66, 'strap')
    w.tube('w_cable', [(-3.2 + .62 * k, .60 * math.cos(k * 1.05), .60 * math.sin(k * 1.05)) for k in range(13)], .26, 'rubber')
    # the drum, and the glass at its foot
    round_ = lambda a0, a1, r: (lambda q: np.maximum(exact.hypot(q[..., 1], q[..., 2]) - r, np.maximum(a0 - q[..., 0], q[..., 0] - a1)))
    w.add('cz_glass', lambda q: np.maximum(round_(D0 - 1.75, D0 + .1, 1.10)(q), (exact.hypot(q[..., 1], q[..., 2]) - q[..., 0] + D0 - 2.35) * .7071), 'greenlit', (D0 - .8, 0, 0), 1.6)
    w.bar('w_ring', (D0 - 2.35, 0, 0), (D0 - 1.65, 0, 0), .84, 'brass')
    w.add('cz_drum', round_(D0, D1, DR), 'dark', ((D0 + D1) / 2, 0, 0), 2.5)
    room = ROOMY[1]
    texel = lambda p: np.stack([(v + r) * TEX for v, r in zip(screen(np.moveaxis(np.asarray(p, float), -1, 0)), room)], -1)
    foot, head_ = texel(np.array([w.there((D0, 0, 0))]))[0], texel(np.array([w.there((D1, 0, 0))]))[0]
    lean_ = (head_[0] - foot[0]) / (head_[1] - foot[1]) if abs(head_[1] - foot[1]) > abs(head_[0] - foot[0]) else None

    if lean_ is not None and abs(lean_) < .36:                               # while it leans no more than that its pipes stand straight, in the middle of it
        foot, lean_ = np.array(((foot[0] + head_[0]) / 2, foot[1])), 0.0

    per = 3 * float(w.k[1]) * (float(exact.hypot(*(texel(np.array([w.there((0, 0, 0))]) + np.array([sdf.RIGHT]) * 1.0) - texel(np.array([w.there((0, 0, 0))])))[0])) / 3)      # texels to one of its units

    def column(p):
        """Whole texels to the right of the staff's middle, row by row, so that the three pipes lean together; where it lies flatter, across it."""
        if lean_ is None:
            q = w.local(p)
            return (q[..., 1] * -t[2] + q[..., 2] * t[1]) * per
        x = texel(p)
        return np.floor(x[..., 0]) - np.floor(foot[0] + (np.floor(x[..., 1]) + .5 - foot[1]) * lean_)
    t = np.asarray(w.into(np.array([sdf.TOWARD]) * 1.0))[0] - np.asarray(w.into(np.zeros((1, 3))))[0]
    t = np.array((0, exact.by(t, w.R[1]), exact.by(t, w.R[2])))
    t = t / max(float(np.sqrt(exact.by(t, t))), 1e-6)
    FIELD[w.s.parts[-1].name] = {'across': column, 'per': lambda p: per + 0 * p[..., 0], 'leans': lambda p: (0. if lean_ == 0 else 1.) + 0 * p[..., 0], 'near': lambda p: (lambda q: q[..., 1] * t[1] + q[..., 2] * t[2])(w.local(p))}
    w.add('cz_lip', lambda q: np.minimum(round_(D0 - .1, D0 + .32, DR + .22)(q), np.maximum(round_(D1 - .02, D1 + .4, DR)(q), (exact.hypot(q[..., 1], q[..., 2]) + q[..., 0] - D1 - DR - .1) * .7071)), 'brass', ((D0 + D1) / 2, 0, 0), 2.8)
    w.add('cz_perch', lambda q: smin(sdf.sphere((BALL, 0, 0), .78)(q), sdf.capsule((D1, 0, 0), (BALL, 0, 0), .5)(q), .2), 'brass', (BALL, 0, 0), 1.6)
    # the eagle

    def body(q):
        """It stands: two legs apart, feathered to the knee, its breast out and up over them, and its neck straight."""
        m = np.stack([q[..., 0], q[..., 1], np.abs(q[..., 2])], -1)
        d = smin(sdf.ellipsoid((17.75, .20, 0), (1.55, 1.15, 1.62))(m), sdf.capsule((16.1, -.15, 0), (17.3, .05, 0), .86)(m), .3)
        d = smin(d, sdf.capsule((18.7, .15, 0), (20.0, .36, 0), .60)(m), .4)             # the neck
        return smin(d, sdf.capsule((15.95, .05, .62), (15.15, .10, .84), .55)(m), .2)          # its thighs

    def legs(q):
        m = np.stack([q[..., 0], q[..., 1], np.abs(q[..., 2])], -1)
        d = sdf.capsule((15.0, .10, .80), (F0 + .25, .15, .74), .30)(m)
        return np.minimum(d, sdf.capsule((F0 + .15, .15, .72), (F0 - .25, .85, .80), .30)(m))      # and its feet, closed on the ball

    def head(q):
        d = smin(sdf.sphere(tuple(h), 1.12)(q), sdf.capsule(tuple(h + BEAK * .2 + (.12, 0, 0)), tuple(h + BEAK * .9 + (.05, 0, 0)), .54)(q), .2)
        return smin(d, sdf.capsule(tuple(h - BEAK * .5 + (.1, 0, 0)), tuple(h - BEAK * 1.25 + (-.25, 0, 0)), .42)(q), .3)      # the feathers at its nape
    h, BEAK = HEAD, np.array((0, math.cos(turn), math.sin(turn)))
    e.add('cz_body', body, 'goldleaf', (17.3, .1, 0), 3.9)
    e.add('cz_legs', legs, 'brass', (14.0, .3, 0), 1.9)
    e.add('cz_head', head, 'goldleaf', tuple(h), 2.0)
    FIELD[e.s.parts[-1].name] = {'turn': lambda p: turn + 0 * p[..., 0]}
    lies = float(1 - abs(screen(tuple(e.R[0]))[1]) / math.hypot(*screen(tuple(e.R[0]))))                       # 0 standing, 1 level
    FIELD[next(q.name for q in e.s.parts if q.name.startswith('cz_body#'))] = {'lies': lambda p: lies + 0 * p[..., 0]}
    e.add('cz_beak', lambda q: smin(sdf.cone(tuple(h + BEAK * 1.0), tuple(h + BEAK * 2.05 - (.05, 0, 0)), .56, .40)(q), sdf.cone(tuple(h + BEAK * 2.1 - (.1, 0, 0)), tuple(h + BEAK * 2.2 - (1.15, 0, 0)), .36, .16)(q), .12), 'brass', tuple(h + BEAK * 1.6 - (.3, 0, 0)), 1.6)

    def tail(q):
        s = clamp((15.9 - q[..., 0]) / 2.6)
        return np.maximum(np.maximum(np.abs(q[..., 1] + .85 + 1.35 * s) - .32, np.abs(q[..., 2]) - .55 - .62 * s), np.maximum(13.5 - q[..., 0], q[..., 0] - 16.1)) * .85
    e.add('cz_tail', tail, 'goldwing', (14.8, -1.5, 0), 2.3)
    # its wings: no more than room to lay their pictures on
    e.add('cz_wing', lambda q: np.maximum(np.maximum(np.abs(q[..., 0] - 15.9 - RISE) - .6, np.abs(q[..., 2]) - LONG + .6), np.abs(q[..., 1]) - .06) * .8, 'goldwing', (15.9 + RISE, 0, 0), LONG + .5)


listing.THINGS['crozier'] = crozier
for n_ in ('', 'xl_'):
    listing.STOW[n_ + 'crozier'] = AWAY                              # on the back it hangs high: the eagle over its bearer's head and not behind it
    named(n_ + 'crozier')
    named('st_' + n_ + 'crozier')
joined('cz_body', 'cz_head')


@paints('cz_drum', 'cz_lip', 'cz_perch', 'cz_glass')
def _(P):
    d = P.on('cz_drum')
    k, per, near_, v = P.field('across'), P.field('per', 3), P.field('near'), P.x - D0
    u = k / per
    front = d & (near_ > 0)
    P.shift += np.where(d, -.6, 0)
    ring = np.abs(exact.hypot(u, v - 2.35) - 1.42) < .20
    P.as_(front & ring & (v > 2.35), 'gilt')
    P.light(front & ring & (v > 2.35), 1.0)
    leans_ = P.field('leans') > .5                                            # leaning, they stand a texel farther apart, so that their steps do not run together
    for x, top in ((-1, 2.5), (0, 3.0), (1, 2.5)):
        bar = front & (np.abs(k - np.round(x * per * np.where(leans_, .95, .67))) < .5) & (v > .7) & (v < top)
        P.as_(bar, 'white')
        P.light(bar, 1.2)
    P.as_(P.on('cz_lip', 'cz_perch') & (P.fbm(.7, 51) > .72), 'verdigris')


@paints('cz_tail', 'cz_body', 'cz_head', 'cz_beak')
def _(P):
    a, b, c = P.x, P.y, P.z
    t = P.on('cz_tail')
    P.dark(t & (np.mod(c + .27, .54) < .20), 1.8)
    y = P.on('cz_body')
    P.dark(y & (a < 18.9) & (a > 15.6) & (np.mod(a, 1.05) < .36) & (np.mod(c / 1.05 + .5 * np.mod(np.floor(a / 1.05), 2), 1.0) < .64), 1.6)      # its breast, scale over scale
    P.dark(y & (a < 15.5), .9)
    P.shift += np.where(y & (a < 19.3), -2.0 * clamp(P.field('lies') * 2.2), 0)           # lying level its whole back is to the light: it is kept darker than its wings and its head
    P.light(P.on('cz_head') | y & (a > 19.1), .5)                            # its head is worn bright by hands
    P.dark(P.on('cz_beak'), .5)
    k = np.stack([a, b, c], -1) - HEAD
    at = P.field('turn')
    BEAK = np.stack([0 * at, exact.cos(at), exact.sin(at)], -1)
    across = np.stack([0 * at, -exact.sin(at), exact.cos(at)], -1)
    y = P.on('cz_head') & (np.abs(exact.total(k * across, -1)) > .30)
    P.light(y & (np.abs(exact.total(k * BEAK, -1) - .50) < .75) & (np.abs(k[..., 0] - .62) < .19), 1.6)      # the brow, and the eye under it
    P.as_(y & (np.abs(exact.total(k * BEAK, -1) - .50) < .36) & (np.abs(k[..., 0] - .10) < .33), 'ink')


# ---- what is laid on
RGB = lambda c: (*(int(c[i:i + 2], 16) for i in (1, 3, 5)), 255)
LEVEL = (128, 128, 255, 255)                                                # a normal straight at the viewer


def by(on, *ways):
    """The texels beside these, each (right, down)."""
    q, out = np.pad(on, 2), np.zeros(on.shape, bool)
    H, W = on.shape
    for i, j in ways:
        out |= q[2 - j:2 - j + H, 2 - i:2 - i + W]
    return out


class Over:
    """What is laid on a finished picture texel by texel, each at how near it is: behind what of the picture is nearer, a line of ink round it and next to that."""

    def __init__(self, E, its):
        fr = E.frame
        self.E, (self.H, self.W) = E, E.img.shape[:2]
        names = [n.split('#')[0] for n in fr.names] + ['']
        mine = np.array([n in its for n in names])[np.where(fr.part >= 0, fr.part, len(names) - 1)] & fr.hit
        self.deep = np.where(fr.hit & ~mine, exact.by(fr.point, TO_US), -1e9)
        self.y, self.x = np.mgrid[:self.H, :self.W]

    def spot(self, w, v):
        x, y = screen(w.there(v))
        return np.array(((x + self.E.anchor[0]) * TEX - self.E.x0, (y + self.E.anchor[1]) * TEX - self.E.y0))

    def lay(self, on, near, colour, normal=None, glow=None):
        hid = self.deep > near
        line = by(on, (1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (2, 0), (0, 2)) & ~on & ~hid
        next_ = on & ~hid & by(hid, (1, 0), (-1, 0), (0, 1), (0, -1))
        body = on & ~hid & ~next_
        self.E.img[line | next_], self.E.glow[line | next_] = RGB(look.OUT), False
        self.E.nrm[line] = LEVEL
        self.E.img[body], self.E.glow[body] = colour[body], False if glow is None else glow[body]
        self.E.nrm[body] = LEVEL if normal is None else normal[body]
        self.deep = np.where((on | line) & ~hid, near, self.deep)


# the long feathers at a wing's end, from its wrist, spread like fingers: root and tip, in texels out and up as they are on a wing seen square that is 22 long
WRIST, FINGERS = 13, (((13, 2.0), (15.4, -7.0)), ((13, 3.2), (19.4, -4.2)), ((13, 4.6), (22.0, .2)), ((13, 5.7), (22.8, 4.6)))


def lay_fingers(O, K, up, out, high, from_, right):
    """Where they are, and how light: each tapers, lit on its upper left side and dark on its lower right."""
    best, step = np.full(K.shape, 9.0), np.zeros(K.shape)
    for (x0, y0), (x1, y1) in FINGERS:
        p, q = np.array((from_, y0 * high)), np.array((from_ + (x1 - WRIST) * out, y1 * high))
        d = (q - p) / exact.hypot(*(q - p))
        along, side = (K - p[0]) * d[0] + (up - p[1]) * d[1], (K - p[0]) * -d[1] + (up - p[1]) * d[0]
        t = along / exact.hypot(*(q - p))
        wide = exact.interp(t, (0, .6, 1), (1.8, 1.35, .9)) * max(high, .9)
        off = exact.hypot(side, np.maximum(along - exact.hypot(*(q - p)) + 1, 0)) / wide
        lit = side * np.sign(-d[1] * (-.6 if right else .6) + d[0] * .8) / wide
        here = (off < 1) & (K >= from_) & (off < best)
        step = np.where(here, np.where(lit > .25, 5, np.where(lit > -.45, 4, 1.6)) - (t > .85), step)
        best = np.where(here, off, best)
    return best < 1, step


def wing(K, x, y, tall, wide, slope, right, turned, seed, far):
    """A wing: its arm, a row of short feathers under that and a long one under those, each of them three texels wide from wherever it is seen. Where it is, and which step of the gilt:
    `K` texels out from the eagle's middle, `y` down from its shoulder, both whole."""
    n = int((LONG - ROOT) * wide) // 3
    n0 = round(LONG * wide) - 3 * n
    i, at = np.clip((K - n0) // 3, 0, n - 1), np.mod(K - n0, 3)
    left = at if right != turned else 2 - at                                 # 0 the texel of a feather that the light falls on
    t, middle = np.clip((K - n0 + .5) / (3 * n), 0, 1), (i + .5) / n
    top = np.floor(.5 + K * slope - (exact.interp(t, *TOP_) - 15) * tall)
    foot = np.floor(.5 + (n0 + 3 * i + 1) * slope - (exact.interp(middle, *FOOT_) - 15) * tall)
    down, over = y - top, foot - y                                           # texels under its upper edge, and above its feather's end
    on = (K >= n0) & (K < n0 + 3 * n) & (down >= 0) & (over >= np.choose(left, (1, 0, 2)))
    on &= by(on, (1, 0), (-1, 0))
    pick = lambda *v: np.choose(left, v)
    step = np.select([down == 0, down == 1, down == 2, down == 3, down == 4, down == 5], [pick(5, 5, 5), pick(5, 5, 4), pick(5, 4, 2), pick(4, 4, 1), pick(1, 1, 2), pick(4, 3, 1)], pick(5, 4, 1))
    step = step - ((over < 3) & (down > 5) & (left < 2)) - (ink.fbm(np.stack([K / 3.4, (y - .5) / 3, 0 * K], -1), .9, seed) > .66) * (down > 1)
    step = np.where((K == n0 + 3 * n - 1) & (down > 0), 4 if right == turned else 2, step)
    from_ = n0 + 3 * round((WRIST / 22 * LONG * wide - n0) / 3)
    fingers, light = lay_fingers(None, K + .5, .5 + K * slope - y, wide * LONG / 22, tall / 3, from_, right != turned)
    on, step = on & (K < from_) | fingers, np.where(fingers, light, step)
    return on, np.clip(step - (down > 2) * far, 0, 6).astype(int)


def twice(A):
    """A picture of numbers twice as large, its steps filled at the corners."""
    Q = np.pad(A, 1, mode='edge')
    n, w, e, s = Q[:-2, 1:-1], Q[1:-1, :-2], Q[1:-1, 2:], Q[2:, 1:-1]
    out, ok = np.repeat(np.repeat(A, 2, 0), 2, 1), (n != s) & (w != e)
    for j, i, p, q in ((0, 0, w, n), (0, 1, e, n), (1, 0, w, s), (1, 1, e, s)):
        out[j::2, i::2] = np.where(ok & (p == q), p, A)
    return out


def lay_wing(O, e, s, far):
    """One of them on the picture. While the eagle stands nearly straight its feathers hang plumb, each column one tone; leaning farther, it is drawn upright and then turned with the staff."""
    o, A, U = (O.spot(e, (a + RISE, 0, s * u)) for a, u in ((15, 0), (16, 0), (15, 1)))
    A, U = A - o, U - o
    tall, lean = math.hypot(*A), math.degrees(math.atan2(A[0], -A[1]))        # texels to a unit up it; how far it leans, clockwise
    along, across = A / tall, np.array((-A[1], A[0])) / tall                  # up the eagle, and to its right as it is seen
    wide, right = abs(float(exact.by(U, across))), float(exact.by(U, across)) > 0
    slope = -FLAT * float(exact.by(U, along)) / wide
    x0, y0, way = math.floor(o[0]), math.floor(o[1]), 1 if right else -1
    X, Y = O.x - x0, O.y - y0
    if abs(lean) <= UPRIGHT:
        on, step = wing(X * way, None, Y, tall, wide, slope + way * math.tan(math.radians(lean)), right, False, 5 + s, far)
    else:
        turned = math.cos(math.radians(lean)) + math.sin(math.radians(lean)) < 0          # the light falls on the other side of its feathers
        R = int(24 * max(wide, tall) / 3) + 6
        y, x = np.mgrid[-R:R + 1, -R:R + 1]
        on, step = wing(x * way, None, y, tall, wide, slope, right, turned, 5 + s, far)
        P = np.where(on, step + 1, 0)
        for _ in range(3):
            P = twice(P)
        c, d = math.cos(math.radians(lean)), math.sin(math.radians(lean))
        i, j = (((X * c + Y * d) + R + .5) * 8).astype(int), (((Y * c - X * d) + R + .5) * 8).astype(int)
        ok = (i >= 0) & (j >= 0) & (i < P.shape[1]) & (j < P.shape[0])
        P = np.where(ok, P[np.clip(j, 0, P.shape[0] - 1), np.clip(i, 0, P.shape[1] - 1)], 0)
        on, step = P > 0, np.maximum(P - 1, 0)
    K, up = (X * across[0] + Y * across[1]) * way, X * along[0] + Y * along[1]
    c = near(e, (15 + RISE, 0, 0))
    O.lay(on, c + (near(e, (16 + RISE, 0, 0)) - c) * up / tall + (near(e, (15 + RISE, 0, s)) - c) * K / wide, np.array([RGB(k) for k in GILT], np.uint8)[step])


@ends('crozier', 'st_crozier', 'xl_crozier', 'st_xl_crozier')
def _(E):
    _, e, _ = E.s.cz
    O = Over(E, ('cz_wing',))
    far, close = sorted(SIDES, key=lambda s: near(e, (15 + RISE, 0, s)))
    lay_wing(O, e, far, near(e, (15 + RISE, 0, close)) - near(e, (15 + RISE, 0, far)) > .7)
    lay_wing(O, e, close, False)
    drum = np.array([n.split('#')[0] == 'cz_drum' for n in E.frame.names] + [False])[np.where(E.frame.part >= 0, E.frame.part, len(E.frame.names))] & E.frame.hit
    kept = E.img[drum].copy()
    tidy(E)
    E.img[drum] = kept                                                       # its three pipes are a texel wide each, and stay so
    gone = marks.swept_clean(E.img, 8)
    E.img[gone], E.nrm[gone], E.glow[gone] = 0, 0, False
