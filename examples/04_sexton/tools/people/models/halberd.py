"""The parish halberd: a staff taller than who leans on it, with a machine at its head. A gilt toothed wheel, driven by a steel pinion beside the socket, works two rams that carry
the bit, a bearded axe; behind it is a beak, over it a spear's point. A skull of bone covers the wheel's hub, a face to either flat: a red lens in a steel ring in one socket, a plate
let in at the temple, a hose that goes in behind the jaw. The model says where all of it is and what hides what; both wheels and the skull are then laid on texel by texel, for the
way they are turned, so that a tooth is a tooth. `a` along it, `b` toward its edge, `c` across."""
from hook import *
from shapes import poly
from arms import At
from lib_iron import tidy
import exact
import marks as MK

# as it stands by their foot, for whoever looks from ahead round to behind (degrees): how far its edge is turned away from them, so that it is an axe with a skull from every side;
# how far it leans out and ahead, so that its beak is clear of their hat
FROM, TURNED_OUT, TIPPED = (0, 26.6, 90, 153.4, 180), (58, 62, 12, 50, 62), ((.22, -.12), (.40, -.12), (.04, .12), (.18, .08), (.20, .06))
STOWED = (0, 0, 48, 0, 0)                                                     # on the back: how far it is turned about its haft
READY = (-12, 30, 0, -25, 45)                                                  # and held ready: how far it is turned about its haft, so that its blade is seen and lies on nobody
FOOT = -31.2
END_ON, NECK = .62, 3.6                                                    # pointed at whoever looks, its head, from there up, is seen as if it were no more so than this: it keeps the pole's line on the screen
AWAY = 'chest', (.2, -5.4, 34.7), (-.33, -.09, .94), (-.95, 0, -.33)            # on the back it hangs high, its skull over its bearer's head and not behind it
AT, THICK = (12.6, 0), .62                                                # the great wheel's middle; half how thick both wheels are
BIG = (3.92, 1.0, 12, .55)                                                # a wheel: to the foot of a tooth, a tooth, how many, half how wide
SMALL, ROUND = (1.50, .90, 8, .37), math.radians(25)                        # the pinion; how far round from the pole it meshes
BETWEEN = BIG[0] + SMALL[0] + (BIG[1] + SMALL[1]) / 2
AT2 = (AT[0] - BETWEEN * math.cos(ROUND), AT[1] - BETWEEN * math.sin(ROUND))
TURN, TURN2 = math.pi + ROUND + math.pi / BIG[2], ROUND                       # a tooth of the one stands in a gap of the other
EDGE_ON = .27                                                             # its flat less square to the viewer than this, a wheel is a bar with teeth
TO_US = np.array(sdf.TOWARD)
STEEL = ('#0f0f12', '#1d1d21', '#303036', '#47474e', '#62626a', '#83828a', '#a9a7aa', '#cfccc8')
RED, HOSE, GORE = look.REDLIT, ('#170807', '#2e110d', '#4a1c15', '#6a2c20', '#8a4230'), ('#1a0706', '#2f0b0a', '#48100f', '#611816')
made(hb_bone=M(BONE, 1.7, 5.0, .05, 2.0, gloss=.2), hb_steel=M(STEEL, 2.6, 6.2, .03, 1.8, gloss=.8), hb_dark=M(STEEL, 1.9, 4.4, .05, 1.6, gloss=.4), hb_cheek=M(STEEL, 3.4, 5.0, .02, 1.6, gloss=.4), hb_edge=M(STEEL, 5.4, 7.0, .02, 1.6, gloss=.6),
     hb_gilt=M(GILT, 1.8, 5.4, .03, 1.8, gloss=1.1), hb_red=M(RED, 1.0, 2.2, gloss=1.0, glow=True), hb_rubber=M(HOSE, 1.0, 3.8, .03, 1.8, gloss=.4), hb_gore=M(GORE, .8, 2.8, .06, 1.4, gloss=.3))
for n_ in ('halberd', 'xl_halberd'):
    listing.STOW[n_] = AWAY


def carried(w):
    """By their foot it leans from the fist, and its edge is turned out; it goes down through the fist by as much as that lifts it, for its foot is on the ground. Held ready it is only turned."""
    holds = listing.HOLDS
    held = lambda *names: any(n in holds and np.allclose(w.R[0], holds[n].a, atol=1e-3) for n in names)
    low, ready = held('X.low'), held('X.guard', 'X.guard^', 'X.guard-')
    st = w.L.startswith('st_')
    if not st and (w.L != 'tool' or not low and not ready):
        return w
    a, b, c = w.R
    face = exact.by(np.array(w.s.b.face.m).T, TO_US)
    i = int(np.argmin(np.abs(np.array(FROM) - abs(math.degrees(math.atan2(face[0], face[1]))))))
    if st or ready:
        t = math.radians((STOWED if st else READY)[i])
        return At(w.s, w.L, w.into, w.out, tuple(w.o), tuple(a), tuple(math.cos(t) * b + math.sin(t) * c), w.k)
    at, t = float(exact.by(np.array(w.s.b.own_at('fore1', w.s.b.fist(1))) - w.o, a)), math.radians(TURNED_OUT[i])
    a1 = np.array(unit(tuple(a + np.array((*TIPPED[i], 0)))))
    b1 = np.array(unit(tuple(b - a1 * (exact.by(b, a1)))))
    slid = at + (FOOT * w.k[0] - at) * (1 - float(a[2] / a1[2]))
    return At(w.s, w.L, w.into, w.out, tuple(w.o + a * at - a1 * slid), tuple(a1), tuple(math.cos(t) * b1 - math.sin(t) * np.cross(a1, b1)), w.k)


def headed(w):
    """Where its head is: on the pole, but for where that is held ready and points at whoever looks."""
    holds = listing.HOLDS
    o = np.asarray(w.there((NECK, 0, 0)), float)
    a = np.array(unit(tuple(np.asarray(w.there((NECK + 1, 0, 0)), float) - o)))
    to = float(exact.by(a, TO_US))
    if w.L != 'tool' or to < END_ON or not any(n in holds and np.allclose(w.R[0], holds[n].a, atol=1e-3) for n in ('X.guard', 'X.guard^', 'X.guard-')):
        return w
    a = np.array(unit(tuple(a - TO_US * to))) * math.sqrt(1 - exact.sq(END_ON)) + TO_US * END_ON
    ahead = np.array(unit(tuple(TO_US - a * float(exact.by(a, TO_US)))))                  # square to it, and as far toward whoever looks as that lets it: its flat
    b = np.cross(ahead, a)
    b = b * (1 if screen(tuple(b))[1] > 0 else -1)                              # its edge down
    t, same = math.radians(18), lambda p: p
    b = math.cos(t) * b + math.sin(t) * ahead
    return At(w.s, w.L, same, same, tuple(o - a * NECK * w.k[0]), tuple(a), tuple(b), w.k)


def near(w, v):
    """How near the viewer a place on it is."""
    return float(exact.by(np.asarray(w.there(v), float), TO_US))


def flat_of(w):
    """Which of its flats is seen, and how squarely."""
    c = np.asarray(w.there((0, 0, 1)), float) - np.asarray(w.there((0, 0, 0)), float)
    k = float(exact.by(c, TO_US)) / size(tuple(c))
    return (1 if k >= 0 else -1), abs(k)


# ---- the skull: `u` to the right of whoever looks at it, `v` up it, `c` toward them, on either flat
LEAN_, MID = .20, .35                                                     # its face looks up a little, to whoever stands over it: how far its chin is out for every unit down; how far before the wheel's middle its own is


def face_(q):
    c, v = q[..., 2], q[..., 0] - AT[0]
    return -(q[..., 1] - AT[1]) * np.where(c < 0, -1, 1), v, np.abs(c) + LEAN_ * v


def own_(u, v, c, s):
    """A place on the face toward `s`, in the halberd's terms."""
    return AT[0] + v, AT[1] - u * s, s * (c - LEAN_ * v)


SMALL_, FLAT_ = .76, .45                                                     # how large it is of what its form is written for, and how deep


def bone_(u, v, c):
    """A face half sunk in the wheel: the crown, the brow, cheekbones, two jaws; sockets and nose let in."""
    u, v, c = u / SMALL_, v / SMALL_, c / FLAT_
    m = np.stack([np.abs(u), v, c], -1)
    E, K = sdf.ellipsoid, sdf.capsule
    d = E((0, 1.10, .55), (2.60, 2.06, 2.15))(m)
    d = smin(d, K((.35, .66, 2.10), (1.85, .78, 1.60), .44)(m), .4)
    d = smin(d, K((1.45, -.82, 1.95), (2.15, -.40, .90), .48)(m), .3)
    d = smin(d, cornered((0, -1.30, 1.40), (1.10, .80, 1.05), .2)(m), .35)
    d = np.minimum(d, np.minimum(cornered((0, -2.70, 1.40), (1.12, .52, 1.00), .2)(m), K((1.25, -2.50, 1.35), (1.98, -.9, .75), .38)(m)))
    d = np.maximum(d, -E((1.10, -.06, 2.85), (.80, .74, 1.0))(m))
    d = np.maximum(d, -E((0, -1.0, 2.65), (.32, .46, .5))(m))
    return np.maximum(d, -E((2.72, -.35, 1.25), (.72, .50, .60))(m))


# by hand, as it is turned to whoever looks, no wider than the hole in the wheel it is set in; both its eyes are seen from before either flat: bone S to X, steel a (light) to e, k the black of a hole, its lens p q r Y
SKULL = {
    'before': (
        '...WWWWTbb...',
        '.WWXXWWTaadd.',
        'WWXXWWWTaaddd',
        'WXXWWWWTaaddd',
        'VWWWWWWTddddU',
        'VVWWWWWVTTTUU',
        'VbbbbVVWWWWVU',
        'bbqqdVVVTkkVU',
        'bqrYqdVkkkkVU',
        'bqrrqdTkkkkVU',
        'VdqqdTTkkkkVU',
        'VVddT##TTVVVU',
        '.VVVT##TVVVU.',
        '..UTkkkkkTU..',
        '..TWkWkWkWT..',
        '..TWkWkWkWT..',
        '..TkkkkkkkT..',
        '...VVkVkVV...',
        '....VVVVV....'),
    'right': (                                                           # its face to the right: more of the lens's side
        '...WWWWTb..',
        '.WWXWWWTab.',
        'WWXXWWWTadd',
        'WXXWWWWTadd',
        'VWWWWWWTddd',
        'VVWWWWWVTTT',
        'UUbbbbVWWVT',
        'UUbbqqdVVkV',
        'TUbqrYqdkkV',
        'TTbqrrqdkkV',
        '.TUdqqdTkkV',
        '.UVVddT##VV',
        '..UUVVT##V.',
        '...TTTkkkV.',
        '....TWkWkW.',
        '....TWkWkW.',
        '....Tkkkkk.',
        '.....VVkVV.',
        '......VVV..'),
    'left': (                                                            # to the left: the black socket and the plate nearest
        '..WWWTbb...',
        '.WXWWTaadd.',
        'WXXWWTaaddd',
        'WXWWWTaaddd',
        'WWWWWTddddU',
        'VWWWWVTTTUU',
        'bbbbVWWWVVU',
        'bqqdVVTkkVU',
        'qrYqTkkkVVU',
        'qrrqTkkkVVU',
        'dqqdTkkkVUU',
        'Vdd##TTVVU.',
        '.VV##VVVUU.',
        '.VkkkTUUU..',
        '.WkWkWTT...',
        '.WkWkWT....',
        '.kkkkkT....',
        '.VVkVV.....',
        '..VVV......')}
SHORT = 3, 16, 12, 5                                                      # which of its rows go first as it is foreshortened
INKS_ = {**dict(zip('STUVWX', BONE)), 'a': STEEL[7], 'b': STEEL[6], 'c': STEEL[5], 'd': STEEL[4], 'e': STEEL[3], 'k': look.OUT, '#': look.OUT, 'p': RED[1], 'q': '#b81f10', 'r': RED[2], 'Y': RED[4]}


def standing(up, k):
    """How its picture stands while every texel of it stays one: 0 on its rows, 90 or -90 laid over by a quarter; None where it has to be turned, or made larger."""
    lean = math.degrees(math.atan2(up[0], -up[1]))
    return next((q for q in (0, 90, -90) if abs(lean - q) < 30), None) if abs(k - 1) < .05 else None


def by_hand(w, s):
    """Which picture of the face toward `s` serves, its way up on the picture in texels a unit, and how large a unit is; None where it is seen from over its crown or under its
    chin, and its form must do."""
    o = np.asarray(w.there(own_(0, 0, MID, s)), float)
    U, V, C = (np.asarray(w.there(own_(*q, s)), float) - o for q in ((1, 0, MID), (0, 1, MID), (0, 0, MID + 1)))
    k = size(tuple(C))
    yaw, high = math.degrees(math.atan2(float(exact.by(U, TO_US)), float(exact.by(C, TO_US)))), float(exact.by(V, TO_US)) / k
    if abs(yaw) > 76 or high < -.80 or high > .90:
        return None
    name = 'before' if abs(yaw) < 32 else 'left' if yaw > 0 else 'right'
    up, full = np.array(screen(tuple(V))) * TEX, SKULL[name]
    if standing(up, k * TEX / 3) is not None:
        less_ = int(round(len(full) * (1 - max(math.sqrt(1 - high * high), .79))))
        return tuple(r for i, r in enumerate(full) if i not in SHORT[:less_]), up, k * TEX / 3, (1, 1)
    return full, up, k * TEX / 3, (max(math.cos(math.radians(yaw)), .80), max(math.sqrt(1 - high * high), .76))


# ---- the bit, the beak, the point
def arc3(p, q, r, n=22):
    """Points along the circle through three places, from `p` by `q` to `r`; its middle and radius."""
    (ax, ay), (bx, by), (cx, cy) = p, q, r
    d = 2 * (ax * (by - cy) + bx * (cy - ay) + cx * (ay - by))
    A, B, C = ax * ax + ay * ay, bx * bx + by * by, cx * cx + cy * cy
    x, y = (A * (by - cy) + B * (cy - ay) + C * (ay - by)) / d, (A * (cx - bx) + B * (ax - cx) + C * (bx - ax)) / d
    R = math.hypot(ax - x, ay - y)
    t = [math.atan2(k[1] - y, k[0] - x) for k in (p, r)]
    return [(x + R * math.cos(k), y + R * math.sin(k)) for k in np.linspace(*t, n)], (x, y), R


less = lambda a, b: (12.4 + (a - 12.4) * .89, 4.6 + (b - 4.6) * .87 if b > 4.6 else b)      # how large it is: its horns drawn in, and its edge
EDGE, EC, ER = arc3(*(less(*q) for q in ((20.7, 5.9), (12.2, 10.1), (2.6, 7.0))))                      # one long curve, its lower point drawn down into a beard
BIT = poly(EDGE + [less(*q) for q in ((4.6, 6.40), (6.1, 6.10), (7.3, 5.3), (8.1, 4.0), (8.5, 1.4), (16.7, 1.4), (17.1, 4.0), (17.7, 5.2), (18.8, 5.80))])      # its cheek runs solid from the socket to both horns
NICKS = ((16.3, .62), (6.9, .74))                                            # two notches in it: where, how far in
deep_ = lambda a, b: ER - exact.hypot(a - EC[0], b - EC[1])                     # how far behind the edge
POINT = poly([(19.1, .74), (20.0, .86), (21.7, 1.90), (23.4, 1.52), (26.0, .78), (28.7, 0), (26.0, -.78), (23.4, -1.52), (21.7, -1.90), (20.0, -.86), (19.1, -.74)])
BEAK = poly([(15.6, -.8), (18.4, -.8), (19.2, -2.2), (19.3, -3.9), (18.6, -5.7), (17.0, -7.2), (14.7, -8.1), (16.0, -6.6), (16.6, -5.1), (16.5, -3.8), (15.8, -2.6)])
RIDGE = (.8, 2.2, 3.9, 5.7, 7.2, 8.1), (17.3, 17.7, 18.0, 17.6, 16.5, 14.7)


def bit(q):
    a, b, e = q[..., 0], q[..., 1], deep_(q[..., 0], q[..., 1])
    d = np.maximum(BIT(a, b), np.abs(q[..., 2]) - exact.interp(e, [0, .95, 3.2], [.13, .36, .46]))
    for x, r in NICKS:
        d = np.maximum(d, (r - e - 1.1 * ER * np.abs(exact.angle(b - EC[1], a - EC[0]) - math.acos((x - EC[0]) / ER))) * .67)
    return d * .92


def ridged(f, half, run):
    """A blade with a ridge down its middle: thin at its edge, `half` thick `run` in from it."""
    return lambda q: np.maximum(f(q[..., 0], q[..., 1]), np.abs(q[..., 2]) - exact.interp(-f(q[..., 0], q[..., 1]), [0, run], [.14, half])) * .88


def cogs(at, kind, turn):
    """A toothed wheel's outline."""
    R, tooth, n, half = kind

    def dist(a, b):
        r, th = exact.hypot(a - at[0], b - at[1]), exact.angle(b - at[1], a - at[0]) - turn
        t = th - np.round(th * n / (2 * math.pi)) * 2 * math.pi / n
        return np.minimum(r - R, np.maximum(np.maximum(np.abs(r * exact.sin(t)) - half, r * exact.cos(t) - R - tooth), R * .8 - r * exact.cos(t)))
    return dist


def halberd(w):
    w = carried(w)
    e = w.s.hb = headed(w)
    if e is w:
        w.bar('w_pole', (-28.6, 0, 0), (9.6, 0, 0), .50, 'dark')
    else:
        w.bar('w_pole', (-28.6, 0, 0), (NECK + .2, 0, 0), .50, 'dark')
        e.bar('w_pole', (NECK - .2, 0, 0), (9.6, 0, 0), .50, 'dark')
    w.bar('w_foot', (-29.6, 0, 0), (-27.2, 0, 0), .85, 'iron')
    w.bar('w_spike', (-29.5, 0, 0), (-31.2, 0, 0), .55, 'iron', .08)
    for a in (-22.6, -13.4, -4.0, 1.4):
        w.bar('w_ring', (a, 0, 0), (a + .8, 0, 0), .88, 'brass')
    for a in (-20.4, -11.2):
        w.bar('w_wrap', (a, 0, 0), (a + 5.6, 0, 0), .68, 'strap')
    if e is w:
        w.tube('w_cable', [(-3.2, -.72, .4), (1.6, -.85, .5), (4.4, -1.1, .5), (6.2, -1.6, .5)], .26, 'rubber')
        w.tube('w_cable', [(-3.2, .72, .3), (1.6, .85, .3), (4.6, 1.0, .3)], .24, 'rubber')
    w.box('w_slip', (-.4, 4.1), (.75, 1.6), .50, 'paper')
    w = e                                                                     # all from here up is its head
    w.disc('w_wax', (3.9, 1.2), .46, .66, 'wax', .4)
    w.plate('hb_socket', [(4.2, -.85), (4.2, .95), (7.5, 1.30), (7.5, -.85)], .95, 'iron', .3)
    w.plate('hb_band', [(4.0, -1.05), (4.0, 1.05), (4.75, 1.05), (4.75, -1.05)], 1.12, 'brass', .2)
    # what carries all of it, behind the wheel; the wheel and what drives it: a disc to lay their pictures on, or a bar with teeth
    w.plate('w_hbtongue', [(7.0, -1.25), (7.0, 1.25), (9.5, 1.3), (9.5, -1.3)], .50, 'iron')
    w.plate('w_hbarm', [(7.4, -.4), (7.4, -2.4), (6.2, -2.8), (5.4, -.6)], .50, 'iron')
    w.plate('w_hbyoke', [(15.0, -1.3), (15.0, 1.3), (18.4, 1.0), (18.4, -1.0)], .50, 'iron')
    seen, k = w.flat = flat_of(w)
    for name, at, kind, turn, mat in (('hb_wheel', AT, BIG, TURN, 'hb_gilt'), ('hb_pinion', AT2, SMALL, TURN2, 'hb_steel')):
        R = kind[0]
        if k > EDGE_ON:
            w.add(name, lambda q, at=at, R=R: np.maximum(exact.hypot(q[..., 0] - at[0], q[..., 1] - at[1]) - R + .1, np.abs(q[..., 2] * seen - THICK + .15) - .15), mat, (*at, 0), R + .2)
        else:
            w.plate(name, cogs(at, kind, turn), THICK, mat, box=tuple((v - R - kind[1], v + R + kind[1]) for v in at))
    w.disc('hb_axle', AT2, .5, .9, 'brass')
    # the bit, on its neck and two rams
    w.add('w_hbbit', bit, 'hb_cheek', (11.7, 6.2, 0), 10.2)
    w.plate('hb_vein', lambda a, b: np.maximum(np.abs(deep_(a, b) - 2.05) - .17, np.abs(a - 12.0) - 5.4), .56, 'greenlit', box=((6.4, 17.6), (5.6, 8.4)))
    for s in SIDES:
        p, q = (AT[0] + 4.05 * s, 1.6), less(AT[0] + 4.75 * s, 6.9)
        m = tuple(.45 * x + .55 * y for x, y in zip(p, q))
        w.tube('w_hbram', [(*p, 0), (*m, 0)], .58, 'hb_dark')
        w.tube('w_hbrod', [(*m, 0), (*q, 0)], .36, 'hb_steel')
        w.disc('w_hbpin', q, .60, .74, 'brass')
    w.add('hb_beak', ridged(BEAK, .56, 1.2), 'hb_steel', (17.0, -4.3, 0), 4.9)
    w.add('hb_point', ridged(POINT, .60, 1.9), 'hb_steel', (23.9, 0, 0), 5.4)
    w.plate('hb_collar', [(18.0, -.95), (18.0, .95), (19.5, 1.20), (19.5, -1.20)], .95, 'brass', .3)
    for s in SIDES:
        w.box('w_tip', (18.3, 19.0), (1.35 * s - .36, 1.35 * s + .36), .32, 'greenlit')
    # the skull: a stand-in to lay its picture on, or its own form and the lens in it
    w.hand = {s: by_hand(w, s) for s in SIDES}
    for s in (seen,) if k > EDGE_ON else SIDES:
        on = lambda f, s=s: (lambda q: np.maximum(f(*face_(q)), .30 - q[..., 2] * s))
        mid, eye = own_(0, 0, .6, s), lambda u, v: exact.hypot(u + 1.12 * SMALL_, v + .04) / SMALL_
        if w.hand[s]:
            w.add('hl_skull', on(lambda u, v, c: sdf.ellipsoid((0, 0, .3), (1.6, 2.2, .9))(np.stack([u, v, c], -1))), 'hb_bone', mid, 3.4)
        else:
            w.add('hl_skull', on(lambda u, v, c: bone_(u, v, c) * .40), 'hb_bone', mid, 3.6)
            w.add('hb_ring', on(lambda u, v, c: np.maximum(np.maximum(eye(u, v) - 1.0, .56 - eye(u, v)), np.maximum(c / FLAT_ - 2.85, 1.8 - c / FLAT_)) * .42), 'hb_steel', mid, 4.0)
            w.add('hb_lens', on(lambda u, v, c: np.maximum(eye(u, v) - .64, np.maximum(c / FLAT_ - 2.75, 1.8 - c / FLAT_)) * .42), 'hb_red', mid, 4.0)
        w.tube('hb_hose', [(4.4, 1.0, .9 * s), (5.8, 1.9, 1.15 * s), (7.6, 2.5, 1.05 * s), (9.4, 2.5, .75 * s), (10.9, 1.7, .45 * s)], .40, 'hb_rubber')


listing.THINGS['halberd'] = halberd


# ---- its marks
@paints('hl_skull', 'hb_hose')
def _(P):
    m = P.on('hl_skull')
    u, v, c = face_(np.stack([P.x, P.y, P.z], -1))
    u, v, c = u / SMALL_, v / SMALL_, c / FLAT_
    au = np.abs(u)
    P.shift += np.where(m, (P.fbm(.6, 3) - .5) * .7, 0)
    front, lid = m & (c > 1.2), .62 + .30 * (au - 1.1)
    sock = front & (exact.hypot((au - 1.16) / .90, (v + .10) / .86) < 1) & (v < lid)
    P.as_(sock, 'ink')
    P.as_(front & (au < .12 + .40 * clamp(-(v + .66) / .6)) & (v < -.62) & (v > -1.36), 'ink')
    P.light(front & ~sock & (v > lid) & (v < lid + .42) & (au < 1.9), 1.2)
    P.light(m & (v > 2.0) & (au < 1.5), .6)
    P.dark(front & ~sock & (au > 1.20) & (v < -1.05), 2.0)
    tooth = front & (v < -1.50) & (v > -2.80) & (au < 1.22)
    P.light(tooth, 1.0)
    P.as_(tooth & (np.mod(P.y - AT[1] + .17, .667) < .30), 'dark')
    P.as_(tooth & (np.abs(v + 2.16) < .16), 'ink')
    over = exact.angle(v - .6, c - .3) * 2.3                                      # how far up from the brow and back over the crown
    P.dark(m & (over > .5) & (over < 4.6) & (np.abs(u + .30 - .22 * np.sign(np.mod(over, 1.1) - .55)) < .16), 2.4)      # one crack
    P.dark(P.on('hb_hose') & (np.mod(P.x + .35 * P.y, .68) < .30), 1.3)


@paints('hb_wheel', 'hb_pinion', 'w_hbbit', 'hb_vein', 'hb_point', 'hb_beak')
def _(P):
    a, b, c = P.x, P.y, P.z
    flat = np.abs(P.n[..., 2]) > .7
    for part, body in (('hb_wheel', 4), ('hb_pinion', 5)):                        # seen on edge: one tone, each tooth lit on its upper side
        m = P.on(part)
        any_, lit_ = MK.rims(P.frame.part, m)
        P.place[m] = np.where(lit_, body + 1, np.where(any_, body - 2, body - .6))[m]
    m, e = P.on('w_hbbit'), deep_(a, b)
    edge = m & (e < .95)                                                      # ground bright, and ground again
    P.as_(edge, 'hb_edge')
    P.place[edge] = np.where(e < .36, 7, 6)[edge]
    rim_, high_ = MK.rims(P.frame.part, m)
    cheek = m & flat & ~edge                                                  # its broad face: one clean tone, a line before the bevel, a groove for the lit line
    P.place[cheek] = np.where(high_, 5.6, 4.7)[cheek]
    P.dark(m & (np.abs(e - 1.10) < .17), 2.0)
    P.dark(cheek & (np.abs(e - 2.05) < .42) & (np.abs(a - 12.0) < 5.7), 1.5)
    P.as_(m & (e > .5) & (e < 2.6) & (exact.hypot(a - 6.6, (e - .9) * 1.1) < 1.9) & (P.fbm(.75, 21) > .50), 'hb_gore')      # never wiped since
    P.as_(P.on('hb_vein') & (np.mod(exact.angle(a - EC[0], b - EC[1]) * 7.5 + .5, 1.0) < .18), 'ink')
    any_, lit_ = MK.rims(P.frame.part, P.on('hb_point', 'hb_beak'))
    q, left = P.on('hb_point') & flat, b * np.sign(c) > 0                         # the facet to the left of whoever looks at it
    P.place[q] = np.where(np.abs(b) < .16, 6.6, np.where(left, 5.4, 3.6))[q]
    P.place[q & lit_ & left] = 7
    q, over = P.on('hb_beak') & flat, a - exact.interp(-b, *RIDGE)
    P.place[q] = np.where(np.abs(over) < .17, 6.4, np.where(over > 0, 5.3, 3.4))[q]
    P.place[q & lit_ & (over > 0)] = 7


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
        fr = self.fr = E.frame
        self.E, (self.H, self.W) = E, E.img.shape[:2]
        names = [n.split('#')[0] for n in fr.names] + ['']
        self.of = lambda *parts: np.array([n in parts for n in names])[np.where(fr.part >= 0, fr.part, len(names) - 1)] & fr.hit
        self.deep = np.where(fr.hit & ~self.of(*its), exact.by(fr.point, TO_US), -1e9)
        self.y, self.x = np.mgrid[:self.H, :self.W]
        self.whose, self.n, self.hand = np.zeros((self.H, self.W), int), 0, np.zeros((self.H, self.W), bool)

    def spot(self, w, v):
        x, y = screen(w.there(v))
        return np.array(((x + self.E.anchor[0]) * TEX - self.E.x0, (y + self.E.anchor[1]) * TEX - self.E.y0))

    def ink(self, on):
        self.E.img[on], self.E.glow[on] = RGB(look.OUT), False

    def lay(self, on, near, colour, normal, glow=None):
        hid = self.deep > near
        line = by(on, (1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (2, 0), (0, 2)) & ~on & ~hid
        next_ = on & ~hid & by(hid, (1, 0), (-1, 0), (0, 1), (0, -1))
        body = on & ~hid & ~next_
        self.ink(line | next_)
        self.E.nrm[line] = LEVEL
        self.E.img[body], self.E.glow[body] = colour[body], False if glow is None else glow[body]
        self.E.nrm[body] = normal[body] if normal.ndim == 3 else normal
        self.n += 1
        self.whose[line | next_], self.whose[body] = 0, self.n
        self.deep = np.where((on | line) & ~hid, near, self.deep)

    def swept(self, least=7):
        """What is left in sight of any of it in fewer texels than that is ink."""
        for n in range(1, self.n + 1):
            todo = {tuple(p) for p in np.argwhere(self.whose == n)}
            while todo:
                lot, more = set(), [todo.pop()]
                while more:
                    y, x = more.pop()
                    lot.add((y, x))
                    for p in ((y + 1, x), (y - 1, x), (y, x + 1), (y, x - 1)):
                        if p in todo:
                            todo.remove(p)
                            more.append(p)
                if len(lot) < least:
                    for y, x in lot:
                        self.E.img[y, x], self.E.glow[y, x] = RGB(look.OUT), False


def lay_wheel(O, w, at, c, kind, turn, ramp, body, seed, rin=0.0, web=None, hub=()):
    """A toothed wheel: every tooth whole, one tone with its upper edges lit and its lower dark, grimed in patches."""
    R, tooth, n, half = kind
    o = O.spot(w, (*at, c))
    A, B = O.spot(w, (at[0] + 1, at[1], c)) - o, O.spot(w, (at[0], at[1] + 1, c)) - o
    x, y = O.x - math.floor(o[0]), O.y - math.floor(o[1])
    D = A[0] * B[1] - A[1] * B[0]
    a, b = (x * B[1] - y * B[0]) / D, (y * A[0] - x * A[1]) / D
    r, th = exact.hypot(a, b), exact.angle(b, a) - turn
    off = lambda n: np.abs(r * exact.sin(th - np.round(th * n / (2 * math.pi)) * 2 * math.pi / n))      # from the middle of a tooth or a spoke
    tip = (r < R + tooth) & (off(n) < half) & (r > R - .6)
    on = tip | (r < R)
    metal = on & (r >= rin)
    step = np.full(on.shape, float(body)) - (ink.fbm(np.stack([a, b, 0 * a], -1), .9, seed) > .62)
    step[metal & ~tip & (r > R - .52) & (r < R - .2)] = body - 1
    step[metal & by(~metal, (-1, 0), (0, -1))] = body - 2
    step[metal & by(~metal, (1, 0), (0, 1))] = body + 1
    colour = np.array([RGB(k) for k in ramp], np.uint8)[np.clip(step, 0, len(ramp) - 1).astype(int)]
    if web:
        colour[on & ~metal] = RGB(web[0])
        colour[on & ~metal & (off(6) < .32)] = RGB(web[1])
    for rad, k in hub:
        colour[r < rad] = RGB(k)
    here = near(w, (*at, c))
    flat = O.of('hb_wheel') & (O.E.img[..., 3] > 0)
    O.lay(on, here + a * (near(w, (at[0] + 1, at[1], c)) - here) + b * (near(w, (at[0], at[1] + 1, c)) - here) + .12, colour, np.median(O.E.nrm[flat], 0).astype(np.uint8) if flat.any() else np.array(LEVEL, np.uint8))


def twice(A):
    """A picture of letters twice as large, its steps filled at the corners."""
    Q = np.pad(A, 1, mode='edge')
    n, w, e, s = Q[:-2, 1:-1], Q[1:-1, :-2], Q[1:-1, 2:], Q[2:, 1:-1]
    out, ok = np.repeat(np.repeat(A, 2, 0), 2, 1), (n != s) & (w != e)
    for j, i, p, q in ((0, 0, w, n), (0, 1, e, n), (1, 0, w, s), (1, 1, e, s)):
        out[j::2, i::2] = np.where(ok & (p == q), p, A)
    return out


def set_up(rows, up, k, part, su=1, sv=1):
    """{(right, down) of its middle: letter}. Standing nearly straight its rows are pushed over one by one, `part` as far as the pole leans, so that its teeth stay whole; lying
    over, or for a larger hand, it is turned, and drawn in by `su` across and `sv` along it."""
    h, w = len(rows), len(rows[0])
    lean = math.degrees(math.atan2(up[0], -up[1]))
    q = standing(up, k)
    if q is not None:
        teeth = [j for j, r in enumerate(rows) if 'WkWk' in r]
        push = lambda j: int(math.floor(-math.tan(math.radians(lean - q)) * part * ((teeth[0] if j in teeth else j) - (h - 1) // 2) + .5))
        laid = {(i - (w - 1) // 2 + push(j), j - (h - 1) // 2): c for j, r in enumerate(rows) for i, c in enumerate(r) if c != '.'}
        return laid if not q else {(-y, x) if q > 0 else (y, -x): c for (x, y), c in laid.items()}
    A = np.full((h + 2, w + 2), ord('.'))
    A[1:-1, 1:-1] = [[ord(c) for c in r] for r in rows]
    for _ in range(3):
        A = twice(A)
    R, t = int(max(h, w) * k * .75) + 1, math.radians(lean)
    y, x = np.mgrid[-R:R + 1, -R:R + 1]
    i, j = (((x * math.cos(t) + y * math.sin(t)) / (k * su) + w / 2 + 1) * 8).astype(int), (((y * math.cos(t) - x * math.sin(t)) / (k * sv) + h / 2 + 1) * 8).astype(int)
    ok = (i >= 0) & (j >= 0) & (i < A.shape[1]) & (j < A.shape[0])
    return {(int(p), int(q)): chr(A[m, n]) for p, q, m, n in zip(x[ok], y[ok], j[ok], i[ok]) if A[m, n] != ord('.')}


def lay_skull(O, w, s):
    """The picture for the way it is turned, as near as a round thing is."""
    rows, up, k, (su, sv) = w.hand[s]
    x0, y0 = np.floor(O.spot(w, own_(0, -.05, MID, s))).astype(int)
    cells = {(x0 + x, y0 + y): c for (x, y), c in set_up(rows, up, k, .65, su, sv).items() if 0 <= y0 + y < O.H and 0 <= x0 + x < O.W}
    on, glow, colour, shown_ = np.zeros((O.H, O.W), bool), np.zeros((O.H, O.W), bool), np.zeros((O.H, O.W, 4), np.uint8), np.zeros((O.H, O.W), int)
    for (x, y), c in cells.items():
        on[y, x], glow[y, x], colour[y, x], shown_[y, x] = True, c in 'rqY', RGB(INKS_[c]), ord(c)
    u, v = (O.x - x0) / (max(abs(x - x0) for x, _ in cells) + .5), (O.y - y0) / (max(abs(y - y0) for _, y in cells) + .5)
    out = np.sqrt(1 - np.minimum(.6 * (u * u + v * v), .75))                     # a low relief, not a ball
    o = O.spot(w, (*AT, THICK * s))                                             # it lies in the wheel's own plane, and stands out from that by no more than a thumb
    A, B, here = O.spot(w, (AT[0] + 1, AT[1], THICK * s)) - o, O.spot(w, (AT[0], AT[1] + 1, THICK * s)) - o, near(w, (*AT, THICK * s))
    D = A[0] * B[1] - A[1] * B[0]
    x, y = O.x - o[0], O.y - o[1]
    plane = here + np.clip((x * B[1] - y * B[0]) / D, -3, 3) * (near(w, (AT[0] + 1, AT[1], THICK * s)) - here) + np.clip((y * A[0] - x * A[1]) / D, -3, 3) * (near(w, (AT[0], AT[1] + 1, THICK * s)) - here)
    O.hand |= np.isin(shown_, [ord(c) for c in 'krqYp#'])                        # its eyes, nose and teeth stay as they were set; its bone and steel are tidied with the rest
    O.lay(on, plane + .3 + .9 * k * out, colour, np.clip(np.stack([(t + 1) * 127.5 + .5 for t in (u, v, out)] + [np.full(u.shape, 255.)], -1), 0, 255).astype(np.uint8), glow)


@ends('halberd', 'st_halberd', 'xl_halberd', 'st_xl_halberd')
def _(E):
    w = E.s.hb
    seen, k = w.flat
    O = Over(E, ('hb_wheel', 'hb_pinion', 'hb_axle') + (('hl_skull',) if w.hand[seen] else ()))
    if k > EDGE_ON:
        lay_wheel(O, w, AT, THICK * seen, BIG, TURN, GILT, 4, 3, rin=2.9, web=(STEEL[1], STEEL[2]))
        lay_wheel(O, w, AT2, (THICK + .2) * seen, SMALL, TURN2, STEEL, 5, 8, hub=((.95, STEEL[2]), (.55, GILT[4])))
    for s in SIDES:
        if w.hand[s] and (s == seen or k <= EDGE_ON):
            lay_skull(O, w, s)
    O.swept()
    kept = E.img[O.hand].copy()
    tidy(E)                                                               # no texel stands alone but what was set by hand
    E.img[O.hand] = kept
    gone = marks.swept_clean(E.img, 8)                          # and no crumb of it shows past its bearer
    E.img[gone], E.nrm[gone], E.glow[gone] = 0, 0, False
