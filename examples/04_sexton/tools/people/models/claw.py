"""A tuned claw, worn over fist and forearm: a boxed iron gauntlet with a skull on its back and on either cheek, four long blades of dark steel ground to an edge, and
that edge alone is lit; a fifth, short and hooked, stands off by itself at the thumb. What feeds them glows low in two slots of the cuff, and one spark at a time jumps
between two blades. The thumb is on the side a thumb is on, so the left one is the right one turned over."""
import exact
from hook import *
from shapes import sparks
import marks as MK
from lib_arms2 import *

CY = look.CYAN
made(cl_blade=M(SOOT, 2.4, 6.6, .04, 1.6, gloss=1.2), cl_edge=M(CY, 2, 2, glow=True), cl_point=M(CY, 3, 3, glow=True), cl_bevel=M(SOOT, 5.4, 7.0, .02, 1.6, gloss=.8), cl_low=M(CY, .8, 2.0, gloss=0, glow=True))
BACK, ROOT = 1.12, 4.4                                                         # half a blade's depth at its root, and where the root is
THUMB = dict(at=(1.6, -1.0, 2.9), way=(.60, -.46, .74), bend=(.45, .70, -.40), long=6.2, deep=1.08, bow=1.30)      # from the side of the box, off and ahead, and hooked back toward the four


REACH = 17.0
FANS = ((-2.25, .55), (-.75, -.15), (.75, .15), (2.25, -.55))            # each blade: how far across, how far its point is thrown up


def talon_at(k, t):
    """A blade at `t` from its root (0) to its point (1): (up, across, half its depth)."""
    c, fan = FANS[k]
    return 1.35 + 2.0 * exact.sin(2.3 * t) * (1 - .30 * t) - 3.0 * t * t + 2.0 * fan * t, c * (1 + .34 * t), 1.12 * exact.raised(1 - t, .72) + .05


def reach(k):
    return REACH - 1.8 * (k in (0, 3))


def edge_of(depth, side_, half, thick):
    """A blade's section: `depth` from its edge, `side_` off its middle; full at the spine, nothing at the edge."""
    k = exact.interp(depth / np.maximum(half, 1e-3), [0, .55, 1.7, 2], [.12, .55, 1.0, .8])
    return np.abs(side_) - thick * k


def thumb_terms(s):
    """The thumb's own axes in the claw's terms, its middle line and depth by how far down it."""
    m = lambda v: np.array((v[0], v[1], -s * v[2]), float)
    o, a = m(THUMB['at']), m(THUMB['way'])
    a = a / exact.length(a)
    u = m(THUMB['bend'])
    u = u - a * (exact.by(u, a))
    u = u / exact.length(u)
    n = np.cross(a, u)

    def own(q):
        r = q - o
        x, y, z = exact.by(r, a), exact.by(r, u), exact.by(r, n)
        t = clamp(x / THUMB['long'])
        mid = -THUMB['bow'] * exact.sin(2.6 * t) * (1 - .25 * t) + 2.0 * t * t
        half = THUMB['deep'] * exact.raised(1 - t, .75) + .05
        return x, t, mid + half - y, z, half           # its edge is on the inside of the hook
    return o, a, u, own


def claw(w, beat=0):
    s = w.s.side
    w.bar('w_cuff', (-6.8, .4, 0), (-1.7, .5, 0), 1.95, 'iron', 2.3)
    for a, r in ((-7.1, 2.2), (-4.4, 2.32)):
        w.bar('w_rim', (a, .4, 0), (a + .62, .4, 0), r, 'brass')
    w.plate('w_clbox', [(-2.4, -2.1), (-2.4, 2.1), (-1.3, 3.2), (2.2, 3.2), (3.4, 2.3), (3.4, -1.3), (2.2, -2.1)], 2.85, 'iron', .7)
    for a, c in ((-5.58, 2.30), (-3.22, 2.38)):                                # two slots in the cuff, and what burns low in them
        w.box('w_clslot', (a - .40, a + .40), (-1.15, 2.15), c, 'dark')
        w.box('cl_slot', (a - .17, a + .17), (-.8, 1.8), c + .10, 'cl_low')
    for k in SIDES:
        w.tube('w_cable', [(-4.0, 2.6, 1.5 * k), (-2.4, 3.6, 1.7 * k), (-.6, 3.6, 2.2 * k), (.6, 3.0, 2.4 * k)], .3, 'rubber')
    w.emblem('skull', (.3, 3.3, 0), (0, 0, 1), (-1, 0, 0), 1.75, .62, 'bone')
    w.emblem('skull', (.3, .5, 0), (0, 1, 0), (-1, 0, 0), 1.75, 3.2, 'bone')
    # its palm: a strap and a buckle over the plate
    w.box('w_clstrap', (-1.35, -.35), (-2.38, -1.7), 2.55, 'leather', .05)
    w.box('w_bolt', (-1.5, -.2), (-2.62, -2.0), .62, 'brass', .05)
    for k, (c, fan) in enumerate(FANS):
        far = reach(k)
        w.add('w_root', cornered((3.75, 1.3, c), (1.0, 1.25, .58), .04), 'dark', (3.75, 1.3, c), 1.9)
        w.add('w_bolt', cornered((3.9, 2.62, c), (.34, .22, .30), .04), 'steel', (3.9, 2.62, c), .6)

        def fang(q, k=k, far=far):
            a = q[..., 0]
            t = clamp((a - ROOT) / (far - ROOT))
            mid, side_, half = talon_at(k, t)
            b, z = q[..., 1] - mid, q[..., 2] - side_
            return np.maximum(np.maximum(np.maximum(b - half * .62, -half - b), edge_of(b + half, z, half, .48 * (1 - .55 * t))), np.maximum(ROOT - a, a - far)) * .70
        w.add('w_clfang', fang, 'cl_blade', ((far + ROOT) / 2, 1.0 + fan, c * 1.17), (far - ROOT) / 2 + 2.6)
    # the thumb: a knuckle on the side of the box, and its own short blade
    o, a_, u_, own = thumb_terms(s)
    w.add('w_clknuckle', sdf.capsule(tuple(o - a_ * .7), tuple(o + a_ * .75), .92), 'iron', tuple(o), 1.9)

    def talon(q):
        x, t, d, z, half = own(q)
        return np.maximum(np.maximum(np.maximum(-d, d - 1.7 * half), edge_of(d, z, half, .46 * (1 - .5 * t))), np.maximum(.3 - x, x - THUMB['long'])) * .70
    w.add('w_clthumb', talon, 'cl_blade', tuple(o + a_ * THUMB['long'] / 2), THUMB['long'] / 2 + 1.6)
    if beat is None:
        return
    rnd = exact.chance(177 + beat)                                            # one spark, between two blades that stand side by side: other two every beat
    k = (1, 0, 2)[beat % 3]
    a = (6.4, 9.0, 7.6)[beat % 3]
    p, q = [(x, talon_at(i, (x - ROOT) / (reach(i) - ROOT))) for i, x in ((k, a), (k + 1, a + rnd(.8, 1.6)))]
    sparks(w, (p[0], p[1][0] + .5, p[1][1]), (q[0], q[1][0] + .5, q[1][1]), beat, 11, 4, .45, .17, name='cl_arc')


listing.THINGS['claw'] = claw
for n_ in ('claw', 'claw_l', 'xl_claw', 'xl_claw_l'):
    named(n_)


@paints('cl_slot', 'w_clfang', 'w_clthumb', 'w_clslot', 'w_clstrap', 'w_clbox', 'w_clknuckle')
def _(P):
    x, y, z = P.x, P.y, P.z
    BEVEL[0] = None
    g = P.on('cl_slot')
    P.place[g] = np.where(np.abs(y - .5) < .55, 2, 1)[g]                        # low, and less toward its ends
    m = P.on('w_clfang')
    for k in range(4):                                                        # a dark spine, a bright bevel, and the edge alone lit
        far = reach(k)
        t = np.clip((x - ROOT) / (far - ROOT), 0, 1)
        mid, c, half = talon_at(k, t)
        mine = m & (np.abs(z - c) < .62)
        d = y - mid + half
        blade(P, mine, d, half, t, x)
    m = P.on('w_clthumb')
    if m.any():
        s = -1 if float(np.median(z[m])) > 0 else 1
        X_, t, d, _, half = thumb_terms(s)[3](P.r)
        blade(P, m, d, half, t, X_)
    b = P.on('w_clbox')
    flat = np.abs(P.n[..., 2]) > .72
    P.dark(b & (np.abs(x - 1.95) < .15), 1.8)                                   # the seam before the knuckles, and a rivet at each corner
    for u, v in ((-1.7, -1.3), (2.4, -1.3), (2.4, 1.8)):
        P.as_(b & flat & (exact.hypot(x - u, y - v) < .26), 'steel')
    P.as_(b & (P.fbm(.55, 21) > .70) & (y < 0), 'rusted')


BEVEL = [None]                                                                 # the bevels of the picture in hand, for `ends`


def blade(P, on, d, half, t, x):
    """Dark steel; a bright bevel along whichever edge of it is uppermost; and along the outer half of the ground edge the current, one texel wide from any side."""
    if not on.any():
        return
    _, lit_ = MK.rims(P.frame.part, on)
    P.dark(on & (d > half * 1.12) & ~lit_ & (P.n[..., 1] < .6), .6)
    P.light(on & (d < half) & (d > .27), .8)
    edge = on & (d < .34)
    # the line of the current: across the way the blade runs on the screen, the one texel nearest its edge
    out = on & (t > .5) & (t < .97)
    gy, gx = np.gradient(np.where(on, x, np.nan))
    run = lambda g: float(np.nanmedian(np.abs(g[out]))) if np.isfinite(g[out]).any() else 0.0
    D = np.where(out, d, 9.0) + exact.total(np.indices(d.shape), 0) * 1e-6
    ax = 0 if out.any() and run(gx) > run(gy) else 1
    lit = out & (d < .42) & (D <= D.min(ax, keepdims=True))
    bevel = ((lit_ & on & (t < .97)) | edge) & ~lit
    P.as_(bevel, 'cl_bevel')
    P.as_(lit, 'cl_edge')
    P.as_(lit & (t > .86), 'cl_point')
    BEVEL[0] = bevel if BEVEL[0] is None or BEVEL[0].shape != bevel.shape else BEVEL[0] | bevel


@ends('claw', 'claw_l', 'xl_claw', 'xl_claw_l')
def _(E):
    tidy(E, keep=E.glow)
    b, BEVEL[0] = BEVEL[0], None
    if b is not None and b.shape == E.img.shape[:2]:                            # a bevel looks up and out, so a lamp finds it from most sides
        b = b & (E.img[..., 3] > 0) & ~E.glow
        for k, v in enumerate((-.35, -.45)):
            E.nrm[b, k] = int(round(127.5 + 127.5 * v))
