"""The champion's, for both hands: a giant's smith's hammer and nothing clever. One short block of forged steel, as long down the haft as their helm is high and half as broad again toward
what it strikes, with a thick band round it where the haft goes through, two bolts and a wedge. Both its ends are beaten out over the waist from use; one corner has broken off. Nobody of
ordinary build lifts it, so it is made in the champion's size alone, and swung by the shock maul's own holds. `a` along the haft, `b` toward what it hits, `c` across. (Its ID is what it
was called when its head was brick.)"""
import exact
from hook import *
from arms import At

STEEL = ('#0f0f12', '#1d1d21', '#313137', '#494950', '#65656b', '#858481', '#aaa69e', '#cbc6ba')
made(slab=M(STEEL, 2.0, 5.0, .04, 1.6, gloss=.3), struck=M(STEEL, 2.9, 6.4, .05, 1.5, gloss=.4), broken=M(STEEL, 2.3, 6.3, .10, 1.9), bandiron=M(STEEL, .7, 3.3, .06, 1.3, gloss=.5),
     bolts=M(STEEL, 2.0, 5.6, .04, 1.2, gloss=.8), slabrust=M(('#1d0f0a', '#381d14', '#573021', '#784731', '#986244'), .5, 3.0, .10, 1.4),
     beam=M(('#17100a', '#2a1e13', '#43311f', '#5f472e', '#7d6141', '#9b7e58'), .5, 3.9, .10, 1.4), driedblood=M(('#120707', '#260c0a', '#3f130f', '#5a1c15'), 1.1, 3.2, .10, 1.4))
A0, A1, B = 9.3, 16.7, 5.3                                                 # the block: from where to where along the haft; half its breadth, toward what it strikes
MID, LIP, CUT = (A0 + A1) / 2, .60, .75                                    # its middle; how far its ends are beaten out over the waist; what is cut off its long edges
HA, HC = (A1 - A0) / 2 - LIP, 2.95                                         # half its waist, along the haft and across
WAIST, END = 3.1, 4.2                                                      # where the waist ends, and where the beaten end begins
BAND, OFF = 1.5, .55                                                       # half the breadth of the band, and how far it stands off
BOLTS = (MID - 1.7, MID + 1.7)
ROLL = {'M.low': (-55, .5), 'M.guard': (76, 0)}                            # where nobody strikes with it: degrees it is turned about its haft, so that it is seen as a hammer from before and from the side; how much farther up it is held
BITES = ((MID - 2.2, B + .25, HC + .7, .95), (MID + 1.3, B + .45, -HC - .7, 1.05), (MID + HA + .8, B - .2, .9, .95), (MID - HA - .9, B + .1, -1.0, .9),
         (MID - 1.7, -B - .1, -HC - .8, .95), (MID - HA - .8, -B - .1, 1.2, .95), (MID + .6, -B - .4, HC + .7, 1.0))      # bites out of the rims: where, how large
SPLITS = ((1, 1, .9), (1, -1, -.6), (-1, 1, -1.5), (-1, -1, .1))           # cracks that run in from a rim: which end, which broad side, where along the haft


def rolled(w):
    for n, (t, up) in ROLL.items():
        if w.L == 'tool' and np.allclose(w.R[0], listing.HOLDS[n].a, atol=1e-3):
            t, (a, b, c) = math.radians(t), w.R
            return At(w.s, w.L, w.into, w.out, tuple(w.o - a * up), tuple(a), tuple(math.cos(t) * b + math.sin(t) * c), w.k)
    return w


def section(a, c, ha, hc, cut):
    a, c = np.abs(a), np.abs(c)
    return np.maximum(np.maximum(a - ha, c - hc), (a + c - ha - hc + cut) * .7071)


def broke(q):
    """The corner that is gone: how far into the gap a place is, less than nothing in what is left. Two rough breaks that meet at a hollow."""
    a, b, c = q[..., 0] - A1, q[..., 1] + B, q[..., 2]
    return np.minimum(a * .88 - b * .42 + c * .22 + 1.75, a * .40 - b * .90 - c * .18 + 2.10) + .10 * exact.sin(2.7 * c + 1.9 * a + 2.3 * b)


def block(q):
    a, b, c = q[..., 0] - MID, q[..., 1], q[..., 2]
    t = np.abs(b)
    lip = LIP * clamp((t - WAIST) / (END - WAIST))
    s = section(a, c, HA + lip, HC + lip, CUT)
    d = np.maximum(np.maximum(s, t - B), np.maximum((s + t - B + .40) * .7071, (s * .34 + t - B + .62) * .94))
    d = np.maximum(d, broke(q))
    for x, y, z, r in BITES:
        d = np.maximum(d, r - np.sqrt(exact.sq(q[..., 0] - x) + exact.sq(b - y) + exact.sq(c - z)))
    return d * .82


def band(q):
    s = section(q[..., 0] - MID, q[..., 2], HA + OFF, HC + OFF, CUT + .1)
    t = np.abs(q[..., 1]) - BAND
    return np.maximum(np.maximum(s, t), (s + t + .28) * .7071) * .95


@things('brickclub', 'M', stow=('chest', (-.8, -6.5, 24.4), (-.50, -.14, .855), (.866, 0, .50)), xl=True)
def brickclub(w):
    w = rolled(w)
    w.bar('bc_haft', (-9.4, 0, 0), (A0 + .4, 0, 0), .66, 'beam', .80, cut_=1.2)
    w.bar('bc_wrap', (-7.9, 0, 0), (-3.5, 0, 0), .90, 'strap', cut_=1.26)
    w.bar('bc_wrap', (-1.5, 0, 0), (3.2, 0, 0), .93, 'strap', cut_=1.26)
    w.bar('bc_iron', (-10.2, 0, 0), (-8.8, 0, 0), 1.02, 'bandiron', cut_=1.2)
    w.add('bc_block', block, 'slab', (MID, 0, 0), size((HA + LIP, B, HC + LIP)) + .3)
    w.add('bc_band', band, 'bandiron', (MID, 0, 0), size((HA + OFF, BAND, HC + OFF)) + .1)
    w.bar('bc_sock', (A0 - 1.9, 0, 0), (A0 + .1, 0, 0), 1.18, 'bandiron', 1.42, cut_=1.2)
    for a in BOLTS:                                                         # they go right through
        w.disc('bc_bolt', (a, 0), .84, HC + OFF + .45, 'bolts', HC, sides=6)
    w.box('bc_end', (A1 - .2, A1 + .65), (-.86, .86), .66, 'beam', .05)     # the haft's end, and the wedge in it
    w.box('bc_wedge', (A1, A1 + .85), (-.20, .20), .72, 'bolts', .02)


@paints('bc_block', 'bc_band', 'bc_haft', 'bc_iron', 'bc_sock', 'bc_wrap', 'bc_bolt', 'bc_end', 'bc_wedge')
def _(P):
    a, b, c = P.x - MID, P.y, P.z
    n = np.abs(P.n)
    s, t = P.on('bc_block'), np.abs(b)
    gap = s & (broke(P.r) > -.10)
    face = s & ~gap & (n[..., 1] > .80) & (t > B - .9)
    side = s & ~gap & ~face
    P.as_(s & ~gap & (t > END - .15), 'struck')
    P.as_(gap, 'broken')
    P.dark(face, .8)
    P.light(s & ~gap & ~face & (t > B - .6) & (n[..., 1] > .30), 1.1)              # the rims are worn bright
    P.shift += np.where(side, (P.fbm(.28, 3) - .5) * 1.7, 0) + np.where(face, (P.fbm(.5, 9) - .5) * 2.0, 0)
    P.dark(side & (np.abs(t - END + .28) < .18), 1.4)                            # the crease under a beaten end
    P.dark(s & ~gap & (np.abs(broke(P.r) + .24) < .15), 1.6)
    flat = side & (n[..., 2] > .8)
    for x, y, L, turn in ((-1.2, 2.3, .9, .9), (1.0, -2.3, .5, 1.1)):               # gouges
        u, v = (a - x) * math.cos(turn) + (b - y) * math.sin(turn), (b - y) * math.cos(turn) - (a - x) * math.sin(turn)
        P.light(flat & (np.abs(u) < L) & (np.abs(v) < .15), 1.6)
        P.dark(flat & (np.abs(u) < L) & (np.abs(v + .28) < .14), 1.4)
    for x, y, z, r in ((1.7, 2.5, 1, .32), (-.9, -2.4, 1, .36), (1.9, -2.2, -1, .36), (-1.8, 2.3, -1, .34)):      # pits
        P.dark(flat & (c * z > 0) & (exact.hypot(a - x, b - y) < r), 1.9)
    for e, z, x in SPLITS:
        P.dark(side & (b * e > B - 1.55) & (c * z > HC - .4) & (np.abs(a - x - .22 * exact.sin(3.4 * (B - b * e))) < .05 + .11 * clamp((b * e - B + 1.5) / 1.5)), 3.0)
    P.as_(side & (P.fbm(.36, 21) - .15 * (t - BAND) + .05 * (c > 0) > .42), 'slabrust')      # rust from where the wet stands, along the band
    P.dark(s & (t < BAND + .22), 1.2)
    for x in BOLTS:
        P.dark(P.on('bc_band') & (exact.hypot(P.x - x, b) < 1.10), 1.5)
    P.as_(P.on('bc_band', 'bc_sock', 'bc_iron') & (P.fbm(.6, 13) > .64), 'slabrust')
    P.light(P.on('bc_band') & (np.abs(t - BAND + .12) < .16), 1.2)
    for x, z, r in ((-1.3, -1.1, .62), (1.2, .9, .72), (-.4, 1.5, .5), (1.6, -1.3, .46)):      # dents in the faces
        d = exact.hypot(a - x, c - z)
        P.dark(face & (np.abs(d - r) < .17) & (a - x + c - z > 0), 1.3)
        P.light(face & (np.abs(d - r) < .17) & (a - x + c - z < 0), 1.0)
    # old blood on the face it lands with, that ran while the head hung down; and thrown back from it along the sides
    spot = np.sqrt(exact.sq(a + 1.5) + exact.sq(.85 * (c - .2))) + 3.4 * (P.fbm(.75, 37) - .5) < 1.85
    for z, half, far in ((-1.15, .24, .2), (.45, .38, 2.4)):
        spot |= (np.abs(c - z - .12 * exact.sin(2.2 * a)) < half) & (a > -1.5) & (a < far)
    thrown = P.noise(np.stack([a * 1.15, b * .10, c * 1.15], -1), 1.0, 8) + .16 * (a < -HA + .2) > .58 + .20 * (B - b)
    P.as_(s & (b > 0) & np.where(face, spot, thrown), 'driedblood')
    g = P.on('bc_wrap')
    P.dark(g & (np.mod(P.x + .35 * b, .95) < .24), 1.3)
    h = P.on('bc_haft', 'bc_end')
    P.shift += np.where(h, (P.noise(np.stack([P.x * .22, b * 1.9, c * 1.9], -1), 1.0, 4) - .5) * 2.0, 0)


@ends('xl_brickclub', 'st_xl_brickclub')
def _(E):
    """A texel unlike all eight round it takes the commonest of their colours, and a crumb of haft seen between two fists goes."""
    off = marks.swept_clean(E.img, 8)
    E.img[off], E.nrm[off], E.glow[off] = 0, 0, False
    step = [(y, x) for y in (-1, 0, 1) for x in (-1, 0, 1) if y or x]
    for _ in range(3):
        v = np.pad(exact.by(E.img.astype(np.int64), (1, 256, 65536, 16777216)), 1)       # a colour a number, 0 where there is nothing
        near_ = np.stack([v[1 + y:v.shape[0] - 1 + y, 1 + x:v.shape[1] - 1 + x] for y, x in step])
        v = v[1:-1, 1:-1]
        for y, x in np.argwhere((v > 0) & ~E.glow & ~(near_ == v).any(0)):
            of = [int(c) for c in near_[:, y, x] if c and int(c) & 0xffffff != 0x0f0d0d]
            if v[y, x] & 0xffffff != 0x0f0d0d and of:
                c = max(sorted(set(of)), key=of.count)
                E.img[y, x] = (c & 255, c >> 8 & 255, c >> 16 & 255, 255)
