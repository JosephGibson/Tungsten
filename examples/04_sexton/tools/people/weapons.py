"""The weapons, each one model in its own terms: `a` along it, away from the hand;
`b` its upper side, or its edge; `c` across it. The fist closes about
(0, 0, 0). `beat` is which of a spark's three pictures.
"""
import exact
from shapes import *
from weaponmarks import *


def storm(w, beat=0):
    """A storm hammer: a block of iron as wide as its bearer's helm, its two
    halves held off the middle by the light between them, the cell that feeds
    it on the haft. `beat` None: nothing loose on it."""
    w.bar('w_haft', (-8.8, 0, 0), (9.6, 0, 0), .58, 'dark')
    w.bar('w_wrap', (-7.6, 0, 0), (-3.4, 0, 0), .76, 'strap')
    w.bar('w_wrap', (-1.6, 0, 0), (2.3, 0, 0), .76, 'strap')
    w.bar('w_foot', (-10.4, 0, 0), (-8.6, 0, 0), 1.2, 'iron')
    w.bar('w_ring', (-8.7, 0, 0), (-8.0, 0, 0), 1.0, 'brass')
    w.bar('w_ring', (-3.3, 0, 0), (-2.7, 0, 0), .96, 'brass')
    w.bar('w_ring', (2.2, 0, 0), (2.9, 0, 0), 1.02, 'brass')
    w.plate('w_case', [(3.4, -1.0), (3.4, 1.0), (4.1, 1.7), (6.7, 1.7), (7.4, 1.0), (7.4, -1.0), (6.7, -1.7), (4.1, -1.7)], 1.45, 'iron', .35)
    for k in range(3):
        w.box('w_lit', (4.35 + .82 * k, 4.8 + .82 * k), (-1.05, 1.05), 1.55, 'arclit')
    for s in SIDES:
        w.tube('w_cable', [(6.9, 1.3 * s, .5), (8.0, 2.6 * s, .8), (9.2, 2.9 * s, .8)], .32, 'rubber')
    h = w.scaled((11.7, 0, 0), .90)                                                 # the head
    h.plate('w_neck', [(7.6, -1.3), (7.6, 1.3), (9.2, 2.3), (9.2, -2.3)], 1.6, 'iron', .3)
    h.plate('w_core', [(9.2, -4.0), (9.2, 4.0), (14.6, 4.0), (14.6, -4.0)], 2.2, 'arclit')
    h.plate('w_middle', [(8.8, -2.6), (8.8, 2.6), (15.0, 2.6), (15.0, -2.6)], 2.45, 'black', .4)
    h.plate('w_face', [(8.1, 3.6), (8.1, 6.0), (8.9, 6.9), (14.9, 6.9), (15.7, 6.0), (15.7, 3.6)], 3.0, 'dark', .6)
    h.plate('w_edge', [(8.0, 5.6), (8.0, 6.05), (8.85, 7.05), (14.95, 7.05), (15.8, 6.05), (15.8, 5.6)], 3.1, 'steel', .6, near=2.2)
    h.plate('w_poll', [(8.5, -3.5), (15.3, -3.5), (15.3, -4.8), (13.9, -6.8), (9.9, -6.8), (8.5, -4.8)], 2.65, 'dark', .6)
    for s in SIDES:
        h.box('w_strip', (8.8, 15.0), (2.55 * s - .28, 2.55 * s + .28), 2.62, 'brass')
    h.emblem('eagle', (11.7, 0, 0), (0, 1, 0), (1, 0, 0), 2.35, 2.72, 'gilt')
    h.plate('w_crown', [(14.8, -1.7), (14.8, 1.7), (15.8, 1.1), (15.8, -1.1)], 1.5, 'brass', .3)
    h.bar('w_spike', (15.6, 0, 0), (18.0, 0, 0), .85, 'steel', .1, cut_=1.42)
    if beat is None:
        return
    rnd = exact.chance(300 + beat)
    sparks(h, (8.4, 7.3, .4), (15.4, 7.3, -.4), beat, 21, 7, .7, .17)
    sparks(h, (rnd(9, 11), 7.0, 0), (rnd(8, 16), 10.2, 0), beat, 22, 4, .7, .16)
    sparks(h, (15.2, 5.6, 0), (17.6, 1.0, 0), beat, 23, 5, .6, .16)
    sparks(h, (8.6, -7.0, 0), (6.0, -3.6, 0), beat, 24, 5, .6, .16)


BLADE = [(2.6, 1.42), (4.4, 1.72), (17.6, 1.40), (21.6, 0), (17.6, -1.40), (4.4, -1.72), (2.6, -1.42)]


def sword(w, sheathed=False):
    """A relic: a broad blade written down its middle, blue fire along both
    edges; golden wings for a guard with a saint's skull between them; a gem
    in the pommel's ring, a vow wound on below the blade."""
    w.bar('w_wire', (-2.6, 0, 0), (1.0, 0, 0), .62, 'black')
    w.disc('w_halo', (-3.7, 0), 1.35, .5, 'gilt')
    w.disc('w_gem', (-3.7, 0), .72, .66, 'relic')
    w.bar('w_collar', (-2.7, 0, 0), (-2.1, 0, 0), .85, 'gilt')
    wing = [(.6, .3), (.5, 1.4), (-.3, 3.0), (-1.2, 5.2), (.4, 4.7), (.7, 3.9), (1.5, 4.1), (1.7, 3.2), (2.4, 3.3), (2.5, 2.4), (3.2, 2.3), (3.1, .3)]
    w.plate('w_wings', union(poly(wing), poly([(a, -b) for a, b in reversed(wing)])), .62, 'gilt', .16, box=((-1.2, 3.2), (-5.2, 5.2)))
    w.emblem('skull', (1.75, 0, 0), (0, 1, 0), (-1, 0, 0), 1.18, 1.05, 'bone')
    if sheathed:
        w.plate('w_sheath', [(2.9, 1.8), (17.8, 1.6), (22.0, .3), (22.0, -.3), (17.8, -1.6), (2.9, -1.8)], .78, 'black', .3)
        for a0, a1 in ((3.0, 4.4), (9.4, 10.0), (16.6, 17.2)):
            w.box('w_band', (a0, a1), (-1.84, 1.84), .9, 'gilt')
        w.plate('w_tip', [(18.8, 1.45), (22.4, .5), (22.4, -.5), (18.8, -1.45)], .9, 'gilt', .2)
        for k in range(3):
            w.box('w_lit', (5.3 + 1.0 * k, 5.75 + 1.0 * k), (-.6, .6), .86, 'relic')
        w.disc('w_wax', (11.4, 0), .62, 1.0, 'wax', .7)
        w.box('w_slip', (11.7, 15.0), (-.6, .6), .88, 'paper')
        return
    f = poly(BLADE)
    w.add('w_blade', lambda q: np.maximum(f(q[..., 0], q[..., 1]) + .26, np.abs(q[..., 2]) - .50 + .16 * np.abs(q[..., 1])) * .95, 'steel', (12.0, 0, 0), 10.0)
    w.add('w_fire', lambda q: np.maximum(np.maximum(f(q[..., 0], q[..., 1]) - .10, -.40 - f(q[..., 0], q[..., 1])), np.maximum(np.abs(q[..., 2]) - .24, 4.0 - q[..., 0])) * .95, 'relic', (12.6, 0, 0), 9.6)
    w.box('w_rune', (4.4, 17.0), (-.56, .56), .56, 'relic')
    w.box('w_slip', (3.0, 4.1), (-1.72, 1.72), .62, 'paper')
    w.disc('w_wax', (3.55, -.75), .55, .8, 'wax', .5)


SAW = Bar(5.4, 19.0, 1.38)


def sawsword(w):
    """A chain saw to fight with: a finned engine with its starter and its
    pipe, a guard over the hand, a long bar. The chain cuts along its edge and
    round its nose; down its back it runs under a riveted cover."""
    w.bar('w_grip', (-2.6, 0, 0), (1.2, 0, 0), .66, 'rubber')
    w.tube('w_loop', [(-3.0, -.3, 0), (-3.2, 2.6, 0), (1.4, 2.7, 0)], .42, 'dark')
    w.bar('w_foot', (-3.6, -.1, 0), (-2.5, -.1, 0), .9, 'iron')
    w.bar('w_trigger', (.3, .5, 0), (.0, 1.4, 0), .22, 'brass')
    w.plate('w_engine', [(.9, 2.8), (.9, -1.5), (1.7, -2.3), (4.8, -2.3), (6.0, -1.3), (6.0, 1.8), (5.2, 2.8)], 1.6, 'enamel', .42)
    for k in range(5):
        w.box('w_fin', (1.75 + .68 * k, 2.1 + .68 * k), (-4.0, -1.6), 1.15, 'iron')
    w.box('w_head', (1.6, 4.9), (-4.3, -3.7), .85, 'dark')
    w.disc('w_starter', (3.0, .6), 1.62, 1.95, 'iron', 1.3)
    w.disc('w_hub', (3.0, .6), .52, 2.1, 'brass', 1.6)
    w.tube('w_pull', [(1.6, 1.7, 1.6), (.7, 1.5, 2.1)], .3, 'rubber')
    w.tube('w_pipe', [(4.6, -2.2, .9), (5.4, -3.2, 1.1), (4.7, -4.6, 1.1), (3.2, -5.0, 1.1)], .44, 'brass')
    w.box('w_mouth', (2.75, 3.05), (-5.3, -4.65), .28, 'ink', at=1.1)
    w.disc('w_filler', (1.6, 2.2), .5, 1.8, 'brass', 1.4)
    w.plate('w_bar', SAW.flat, .40, 'steel', box=((5.4, 20.4), (-1.4, 1.4)))
    w.plate('w_slot', [(7.4, .30), (16.2, .30), (16.2, -.14), (7.4, -.14)], .48, 'ink')
    w.disc('w_nose', (19.0, 0), .72, .62, 'iron')
    w.disc('w_hub', (19.0, 0), .28, .74, 'brass')
    w.add('w_chain', chain_of(SAW), 'dark', (12.8, 0, 0), 9.0)
    teeth = cutters_of(SAW)
    w.add('w_cutter', lambda q: np.maximum(teeth(q), np.minimum(-.6 - q[..., 1], 19.4 - q[..., 0])), 'steel', (12.8, 0, 0), 9.6)
    # the cover: a long channel over the back of the chain, its lip toward the bar, its end turned round the nose
    w.plate('w_cover', [(5.2, -.62), (18.6, -.62), (19.9, -1.05), (20.3, -1.9), (19.2, -2.62), (7.6, -2.62), (6.4, -3.3), (5.2, -3.3)], .80, 'dark', .22)
    w.plate('w_lip', [(6.0, -.40), (18.7, -.40), (18.9, -.98), (6.0, -.98)], .90, 'steel', near=.58)


BIT = Arc((10.6, -3.0), 10.6, .60)
BIT_ = poly([(8.7, .2), (8.5, 1.6), (7.7, 2.9), (6.2, 4.2), (4.5, 5.35)] + [(10.6 + 10.6 * math.sin(t), -3.0 + 10.6 * math.cos(t)) for t in np.linspace(-.60, .60, 13)] + [(16.7, 5.35), (15.0, 4.2), (13.5, 2.9), (12.7, 1.6), (12.5, .2)])


def sawaxe(w):
    """An axe with a chain saw's edge: a flared bit at the haft's end, narrow
    at its eye, the chain running round it from horn to horn; behind the eye
    the engine, for a weight, with its fins and two pipes. All of it bare iron."""
    w.bar('w_haft', (-6.4, 0, 0), (13.4, 0, 0), .56, 'dark')
    w.bar('w_wrap', (-3.6, 0, 0), (2.4, 0, 0), .76, 'strap')
    w.bar('w_foot', (-7.4, 0, 0), (-5.8, 0, 0), 1.05, 'iron')
    for a in (-4.3, 2.3):
        w.bar('w_ring', (a, 0, 0), (a + .7, 0, 0), .96, 'steel')
    w.tube('w_cable', [(2.9, -.9, .5), (5.6, -1.15, .6), (8.2, -1.7, .6)], .26, 'rubber')
    w.plate('w_eye_', [(7.9, -1.3), (7.9, 1.0), (8.6, 1.7), (12.6, 1.7), (13.3, 1.0), (13.3, -1.3)], 1.15, 'iron', .3)
    w.plate('w_engine', [(7.7, -4.0), (7.7, -.7), (8.3, -.2), (12.9, -.2), (13.5, -.7), (13.5, -3.3), (12.7, -4.0)], 1.5, 'dark', .4)
    for k in range(5):
        w.box('w_fin', (8.1 + .90 * k, 8.55 + .90 * k), (-5.6, -3.7), 1.15, 'iron')
    w.disc('w_starter', (10.6, -2.1), 1.45, 1.85, 'iron', 1.2)
    w.disc('w_hub', (10.6, -2.1), .48, 1.98, 'steel', 1.5)
    for k in (0, 1):
        w.tube('w_pipe', [(8.4, -2.0 - 1.0 * k, 1.0), (7.0, -2.5 - 1.05 * k, 1.1), (5.7, -2.6 - 1.05 * k, 1.1)], .38, 'iron')
    box = ((4.3, 16.9), (.1, 7.7))
    w.plate('w_bit', BIT_, .46, 'rusted', .1, box=box)
    w.plate('w_rail2', lambda a, b: np.maximum(BIT_(a, b), -.70 - BIT_(a, b)), .58, 'steel', box=box)
    def rim(q, d0, d1, half, more=.05):                                     # along the edge alone, not down its sides
        th, r = exact.angle(q[..., 0] - BIT.c[0], q[..., 1] - BIT.c[1]), exact.hypot(q[..., 0] - BIT.c[0], q[..., 1] - BIT.c[1])
        return np.maximum(np.maximum(np.maximum(r - BIT.R - d1, d0 - r + BIT.R), np.abs(q[..., 2]) - half), BIT.R * (np.abs(th) - BIT.wide - more)) * .9
    w.add('w_chain', lambda q: rim(q, -.12, .42, .50), 'dark', (10.6, 5.6, 0), 7.2)
    teeth = cutters_of(BIT, 2.1, 1.08)
    w.add('w_cutter', lambda q: np.maximum(teeth(q), rim(q, -.4, 2.2, .5, .09)), 'steel', (10.6, 6.0, 0), 8.4)
    for s in SIDES:
        at = (10.6 + 9.9 * math.sin(.56) * s, -3.0 + 9.9 * math.cos(.56))
        w.disc('w_nose', at, .80, .72, 'iron')
        w.disc('w_hub', at, .30, .84, 'steel')
    w.bar('w_spike', (13.2, 0, 0), (17.0, 0, 0), .95, 'steel', .1, cut_=1.42)


PANE = 1.45                                                              # how far before the fist the shield's plate is
LOW_ = -2.6                                                               # and how far below it the plate's middle


def bowed(q):
    """How far a point is before a shield's plate, which bows about the arm."""
    return q[..., 2] - PANE + .024 * exact.sq(q[..., 0]) - .25


def shield(w):
    """A Warden's: a tall wall bowed a little about the arm, its corners cut.
    `a` across it, `b` up it, `c` out to whoever is before it; the fist is on
    its grip. Without: a barred glass, and the eagle where the bar crosses.
    Within: bare iron, two ribs, a pad and the grip."""
    half, high = 5.5, 11.2

    def panel(q, v0, v1, grow=0.0):
        a, b, v = np.abs(q[..., 0]), q[..., 1] - LOW_, bowed(q)
        d = np.maximum(np.maximum(np.abs(b) - high + .05 * a * a * (b > 0), (a * .62 + np.abs(b) * .785) - 10.55), a - half)
        return np.maximum(np.maximum(v0 - v, v - v1), d - grow) * .84

    def part(name, f, mat, at=(0, 0), r=12.9):
        w.add(name, f, mat, (at[0], LOW_ + at[1], PANE), r)
    up = lambda q, at, h: np.abs(q[..., 1] - LOW_ - at) - h
    part('slab', lambda q: panel(q, -.20, .42), 'ceramic')
    part('w_lining', lambda q: panel(q, -.50, -.10, -.3), 'dark')
    part('slabrim', lambda q: np.maximum(panel(q, -.80, .78, .16), -panel(q, -9, 9, -.95)) * .9, 'iron', r=13.1)
    part('crossbar', lambda q: np.maximum(panel(q, .2, .80), up(q, .4, .85)) * .9, 'ceramic2', (0, .4), 6.4)
    part('sightrim', lambda q: np.maximum(panel(q, -.86, .86), np.maximum(np.abs(q[..., 0]) - 2.95, up(q, 6.4, 1.65))) * .9, 'iron', (0, 6.4), 3.8)
    part('sight', lambda q: np.maximum(panel(q, -.98, .98), np.maximum(np.abs(q[..., 0]) - 2.3, up(q, 6.4, 1.02))) * .9, 'glass', (0, 6.4), 3.0)
    for a in (-.8, .8):
        part('bar_', lambda q, a=a: np.maximum(panel(q, .5, 1.2), np.maximum(np.abs(q[..., 0] - a) - .2, up(q, 6.4, 1.4))) * .9, 'iron', (a, 6.4), 2.2)
    for a, b in ((-4.2, -7.6), (4.2, -7.6), (-4.3, .4), (4.3, .4), (-4.2, 7.6), (4.2, 7.6)):
        p = (a, LOW_ + b, PANE + .97 - .024 * a * a)
        w.add('rivet', cornered(p, (.42, .42, .34), .03), 'brass', p, .8)
    k = 3.1                                                                # the eagle, on its outer side alone
    part('k_eagle', lambda q: np.maximum(np.maximum(EAGLE(q[..., 0] / k, (q[..., 1] - LOW_ - .5) / k) * k, bowed(q) - 1.12), .3 - bowed(q)) * .8, 'gilt', (0, .5), 4.4)
    w.s.bears('eagle', (0, LOW_ + .5, PANE), X, Y, k, EAGLE, one_side=True)
    # within: two ribs, a pad for the forearm, the grip on its two feet
    for s in SIDES:
        part('w_rib', lambda q, s=s: np.maximum(panel(q, -1.05, -.40), np.maximum(np.abs(q[..., 0] - 3.35 * s) - .42, up(q, -1.6, 7.4))) * .9, 'iron', (3.35 * s, -1.6), 7.8)
        w.box('w_foot', (1.55 * s - .3, 1.55 * s + .3), (-.45, .45), .75, 'iron', at=.55)
    part('w_brace', lambda q: np.maximum(panel(q, -1.0, -.40), up(q, -3.2, .5)) * .9, 'iron', (0, -3.2), 5.8)
    w.bar('w_hand', (-1.7, 0, 0), (1.7, 0, 0), .46, 'strap')


# ------------------------------------------------------------ what is painted on them
def worn(m, r, over):
    """Paint gone from a housing, to the iron."""
    over[m & (fbm(r, .62, 31) > .66)] = 'iron'
    over[m & (np.abs(fbm(r, .62, 31) - .655) < .02)] = 'rusted'


def starter(on, x, y, shift, over, R):
    """The pull-start's slotted cover."""
    m = on('w_starter')
    a, rr = exact.angle(y, x), exact.hypot(x, y)
    over[m & (rr > .62) & (rr < R - .28) & (np.mod(a * 4 / np.pi, 1.0) < .46)] = 'ink'
    shift[m & (rr >= R - .28)] += 1.0


def chain(on, bar, x, y, shift, over):
    """Links: a rivet in each, a gap between."""
    s, d = bar.at(x, y)
    m = on('w_chain')
    k = np.mod(s, .85)
    over[m & (k < .24)] = 'ink'
    over[m & (np.abs(k - .54) < .17) & (np.abs(d - .15) < .2)] = 'steel'
    shift[on('w_cutter')] += .8


@marked
def on_storm(on, face, top, x, y, z, r, shift, over):
    m = on('w_face')
    shift[m & (np.abs(y - 4.2) < .17)] -= 1.6
    shift[m & (np.abs(x - 11.9) < .15) & (y > 6.4)] -= 1.4
    slot = m & face & (np.mod(x + .1, 1.42) < .62) & (x > 8.9) & (x < 14.9)
    over[slot & (y > 4.7) & (y < 5.7)] = 'arclit'
    shift[slot & (y > 4.3) & (y <= 4.7)] += 1.6
    m = on('w_poll')
    shift[m & (np.abs(y + 4.2) < .17)] -= 2.0
    over[m & face & dot(x, y, ((9.8, -5.1), (11.9, -5.1), (14.0, -5.1)), .33)] = 'steel'
    m = on('w_middle')
    over[m & face & dot(x, y, ((9.5, 1.55), (9.5, -1.55), (14.3, 1.55), (14.3, -1.55)), .24)] = 'steel'
    m = on('w_case')
    over[m & face & (x < 4.1) & (np.mod(x + y, .9) < .42)] = 'law'
    m = on('w_core')
    shift[m] += ((fbm(r, .9, 11) - .45) * 2.2)[m]


@marked
def on_sword(on, face, top, x, y, z, r, shift, over):
    m = on('w_wire')
    over[m & (np.mod(x + .35 * y, .66) < .26)] = 'gilt'
    m = on('w_blade')
    a = np.abs(y)
    shift[m & (a > .62) & (a < .80)] -= 1.8
    shift[m & (a >= .80)] += .5
    over[m & face & (a < .62)] = 'dark'
    m = on('w_rune')                                                       # its writing: a sign to every two texels of the blade
    k = np.floor((x - 4.4) / 1.36)
    u, v = (x - 4.4) / 1.36 - k, y
    bits = lambda seed: ink.noise(np.stack([k * 7.3, np.floor((v + .6) / .34) * 5.1 + seed, np.floor(u / .25) * 3.7], -1), 1.0, 9) > .52
    glyph = (u < .75) & ((np.abs(v) < .17) | bits(0))
    over[m & ~glyph] = 'dark'
    shift[m & glyph] += 1.2
    m = on('w_fire')
    shift[m] += ((fbm(r, .8, 61) - .42) * 3.2)[m]
    m = on('w_wings')
    shift[m & (np.abs(y) > 1.1) & (np.mod(np.abs(y) - .55 * x, .66) < .22)] -= 2.3
    m = on('w_halo')
    shift[m & (np.abs(exact.hypot(x + 3.7, y) - 1.0) < .12)] -= 1.8
    m = on('w_sheath')
    over[m & face & (np.abs(y) < .16) & (x > 9.4) & (x < 14.4)] = 'gilt'
    shift[on('w_band') & (np.mod(y, .8) < .2)] -= 1.6


@marked
def on_sawsword(on, face, top, x, y, z, r, shift, over):
    m = on('w_engine')
    over[m & face & (y > 1.7) & (np.mod(x - y, 1.3) < .62)] = 'ink'
    worn(m, r, over)
    over[m & face & dot(x, y, ((1.5, -1.1), (5.3, -1.1)), .25)] = 'steel'
    starter(on, x - 3.0, y - .6, shift, over, 1.62)
    chain(on, SAW, x, y, shift, over)
    m = on('w_bar')
    over[m & face & (np.abs(y - .78) < .24) & (np.abs(np.mod(x, .62) - .31) < .15) & (x > 7.6) & (x < 10.2)] = 'ink'
    over[m & rust(r, .66, 39)] = 'rusted'
    shift[on('w_fin')] += .5
    shift[on('w_pipe') & rust(r, .55, 37)] -= 1.8
    m = on('w_cover')                                                      # bolts along it, a seam at every third
    over[m & face & (np.abs(y + 1.72) < .27) & (np.abs(np.mod(x - 6.6, 2.1) - .5) < .27) & (x > 6.6) & (x < 19.4)] = 'steel'
    shift[m & face & (np.abs(np.mod(x - 6.6, 4.2) - 3.6) < .15)] -= 1.8
    shift[m & (y < -2.35)] += .9
    over[m & rust(r, .70, 35)] = 'rusted'


@marked
def on_sawaxe(on, face, top, x, y, z, r, shift, over):
    starter(on, x - 10.6, y + 2.1, shift, over, 1.35)
    chain(on, BIT, x, y, shift, over)
    m = on('w_bit')
    over[m & (fbm(r, .5, 53) > .50)] = 'steel'
    d = exact.hypot(x - 10.6, y + 3.0)
    shift[m & face & (np.abs(d - 7.2) < .16) & (np.abs(x - 10.6) < 3.6)] -= 1.8                     # two lines pressed in it, about the eye
    m = on('w_engine')
    over[m & (fbm(r, .62, 31) > .68)] = 'steel'                             # bare at the knocks
    over[m & (np.abs(fbm(r, .62, 31) - .672) < .02)] = 'rusted'
    over[m & face & dot(x, y, ((8.4, -.9), (12.8, -.9), (8.4, -3.4), (12.8, -3.4)), .25)] = 'steel'
    m = on('w_eye_')
    over[m & face & dot(x, y, ((8.7, .95), (10.6, 1.1), (12.5, .95)), .27)] = 'steel'
    shift[on('w_pipe') & rust(r, .55, 37)] -= 1.8
    over[on('w_pipe') & (x < 6.0)] = 'ink'


@marked
def on_shield(on, face, top, x, y, z, r, shift, over):
    """The law's band, the sign, a line of the law, on its outer side; dents and scratches within."""
    out = bowed(r) > .12
    v = y - LOW_
    s = on('slab') & out
    over[s & (v < -6.8) & (v > -9.0) & (np.mod(x + v, 2.6) < 1.3) & (np.abs(x) < 2.7) & (over != 'chip')] = 'law'
    over[s & bell_on(x, v + 4.5, 1.12)] = 'white'
    shift[on('sight') & (np.mod(x + v, 1.6) < .5)] += 1.4
    m = on('w_lining')
    shift[m] += ((fbm(r, .5, 13) - .5) * 1.5)[m]
    shift[m & (np.abs(fbm(r, .8, 47) - .5) < .02)] += 1.6
    over[m & rust(r, .72, 35)] = 'rusted'
    over[on('w_rib') & (np.abs(np.mod(v + .6, 3.0) - 1.5) < .27)] = 'steel'


THINGS.update({f.__name__: f for f in (storm, sword, sawsword, sawaxe, shield)})
