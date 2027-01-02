"""The marks painted on a traced layer, and the layer's picture cut from its
frame, with its own ink.

The marks here are of what the painter makes itself: a Warden's plate, boots,
straps and rings, and an emblem on anything. `weaponmarks.py` has those of a
thing in the hand, and each model its own (`hook.py`).
"""
import exact
from solid import *
from look import *

MERGED = (('cranium', 'jaw', 'brow', 'nose', 'cheek'), ('foot', 'shaft'), ('pot', 'rim'))      # one surface: no ink between its parts
CERAMIC_ = ('breast', 'gorget', 'lames', 'tasset', 'knee', 'greave', 'sabaton', 'elbow', 'vambrace', 'knuckles', 'pauldron', 'under lame', 'dome', 'mask', 'brow_', 'slab', 'pot', 'rim', 'crest', 'yoke_', 'shoulder_', 'vamplate', 'haute', 'nape', 'cheekbar', 'ridge_', 'crossbar')
IRON_ = ('feed', 'vent', 'iron', 'casing', 'slabrim', 'faceplate', 'earcup', 'drum', 'band', 'ring')
MADE = {*CERAMIC_, *IRON_, 'rim_', 'buckle', 'suit', 'loin', 'cuff', 'haft', 'writ', 'hose', 'foot', 'shaft'}      # all that `own_marks` knows


def own_normal(frame):
    """Each texel's way out in its bone's own terms, from its neighbours' rest points."""
    r = frame.rest
    a, b = np.zeros_like(r), np.zeros_like(r)
    a[:, 1:-1], b[1:-1] = r[:, 2:] - r[:, :-2], r[2:] - r[:-2]
    n = np.cross(a, b)
    return n / np.maximum(np.sqrt(exact.total(n * n, -1, keepdims=True)), 1e-9)


def fbm(p, s, seed=0):
    return ink.fbm(p, s, seed)


def paint(frame, names):
    """(steps to add along its ramp, a material in place of its own) for every texel."""
    if not hasattr(frame, 'rest_normal'):
        frame.rest_normal = own_normal(frame)
    shift, over = np.zeros(names.shape), np.full(names.shape, '', dtype=object)
    plain = [n.split('#')[0] for n in frame.names]
    at = np.where(frame.part >= 0, frame.part, len(plain))
    base = np.array(plain + [''], dtype=object)[at]
    on = lambda *k: np.array([n in k for n in plain] + [False])[at]
    held = any(n.startswith('w_') for n in plain)
    if held or not MADE.isdisjoint(plain):
        own_marks(frame, on, shift, over)
    if held:
        THING(frame, on, shift, over)
    for n, mark in frame.emblems.items():
        emblem_marks(frame, frame.part == frame.names.index(n), *mark, shift, over)
    return shift + MODELS(frame, base, on, over), over


def THING(frame, on, shift, over):
    """A thing's in the hand: `weaponmarks.weapon`, once it is loaded."""


def MODELS(frame, base, on, over):
    """Every model's: `hook.paint_all`, once it is loaded."""
    return 0.0


def rims(part, on):
    """The border texels of the parts in `on`: (any side, the lit side)."""
    up, left = np.full_like(part, -2), np.full_like(part, -2)
    down, right = np.full_like(part, -2), np.full_like(part, -2)
    up[1:], left[:, 1:], down[:-1], right[:, :-1] = part[:-1], part[:, :-1], part[1:], part[:, 1:]
    lit_ = on & ((up != part) | (left != part))
    dark_ = on & ((down != part) | (right != part))
    return lit_ | dark_, lit_


WSOFT = ('w_slip', 'w_wax', 'w_arc', 'w_fire', 'w_rune', 'w_lit', 'w_core', 'w_jar', 'w_gem', 'w_cable', 'w_red', 'w_redlens', 'w_studs', 'w_cutter', 'w_blue', 'w_eye', 'w_tip', 'w_heat', 'w_phos', 'w_line')


def facets(frame, on, sharp=.94):
    """Where two planes of one part meet: (the lighter side of an edge that
    stands out, the darker side of one let in)."""
    n, part, at = frame.normal, frame.part, frame.point
    lit = exact.total(n * np.array(frame.key), -1)
    out, into = np.zeros(on.shape, bool), np.zeros(on.shape, bool)
    for ax in (0, 1):
        a, b = [slice(None)] * 2, [slice(None)] * 2
        a[ax], b[ax] = slice(0, -1), slice(1, None)
        a, b = tuple(a), tuple(b)
        edge = on[a] & on[b] & (part[a] == part[b]) & (exact.total(n[a] * n[b], -1) < sharp)
        convex = exact.total((at[b] - at[a]) * (n[b] - n[a]), -1) > 0
        first = lit[a] >= lit[b]
        out[a] |= edge & convex & first
        out[b] |= edge & convex & ~first
        into[a] |= edge & ~convex & ~first
        into[b] |= edge & ~convex & first
    return out, into


def bell_on(u, v, k=1.0):
    """The Assize's sign about (0, 0), `k` units to a unit: a bell over a level beam."""
    u, v = u / k, v / k
    beam = (np.abs(v + 1.35) < .27) & (np.abs(u) < 1.55)
    bell = (v > -.75) & (v < 1.6) & (np.abs(u) < exact.interp(v, [-.75, -.4, .2, 1.0, 1.6], [1.25, .92, .78, .66, .2]))
    return beam | bell


def own_marks(frame, on, shift, over):
    """The painter's own: fired plate, iron, cloth and leather."""
    r = frame.rest
    x, y, z = r[..., 0], r[..., 1], r[..., 2]
    ax, n1, n2 = np.abs(x), fbm(r, .55, 3), fbm(r, .9, 9)
    ce, fe = on(*CERAMIC_), on(*IRON_)
    shift += np.where(fe, (n2 - .5) * 1.6, 0) + np.where(on('haft'), (n2 - .5) * 1.4, 0) + np.where(on('loin'), (n1 - .5) * .9, 0)
    shift -= np.where(on('cuff') & (np.abs(np.mod(z + .27 * y, 1.9) - .5) < .16), .8, 0)
    over[on('writ') & (np.mod(z, .72) < .3)] = 'ink'
    any_, lit_ = rims(frame.part, ce)
    # fired plate: a bright arris to the light, chipped pale to the clay at its edges, crazed
    hard = ce | fe | on('rim_', 'buckle', *(n for n in {q.split('#')[0] for q in frame.names} if n.startswith('w_') and n not in WSOFT))
    out_, in_ = facets(frame, hard)
    shift += np.where(out_, np.where(on('greave', 'lames', 'vambrace', 'elbow'), .7, 1.5), 0) - np.where(in_, 1.3, 0)
    shift += np.where(lit_ & ~out_, 1.0, 0) - np.where(any_ & ~lit_, .4, 0)
    shift += np.where(ce, (fbm(r, .4, 13) - .5) * .55, 0)
    over[(lit_ | out_) & ce & (fbm(r, .62, 31) > .74) & ~on('crest', 'dome', 'brow_', 'mask', 'sabaton', 'greave', 'elbow', 'rim')] = 'chip'
    any_i, lit_i = rims(frame.part, fe)
    shift += np.where(lit_i, .8, 0)
    shift -= np.where(fe & (fbm(r, .8, 23) > .63), 1.2, 0)
    # a shoulder: the law's sign on its outer face
    p = on('pauldron')
    over[p & (np.abs(frame.rest_normal[..., 0]) > .82) & bell_on(y + .45, z - 31.15, .80)] = 'white'
    # the breast: a number in tallies, a seam at the side
    b = on('breast')
    over[b & (y > 0) & (np.abs(z - 29.3) < .68) & (np.abs(np.mod(x - .9, .72) - .36) < .19) & (x > .9) & (x < 3.06)] = 'white'
    shift -= np.where(b & (np.abs(y + .35) < .2) & (z < 31), 2.0, 0)
    shift -= np.where(on('lames') & (np.mod((z - 22.5) / 1.5, 1.0) > .86), 2.2, 0)
    over[on('tasset') & (np.abs(z - 16.3) < .30) & (over != 'chip')] = 'law'
    shift -= np.where(on('greave') & (np.abs(z - 8.6) < .16), 1.8, 0)
    shift -= np.where(on('sabaton') & (np.mod(y, 1.25) < .24) & (y > .6), 1.6, 0)
    shift -= np.where(on('suit') & (np.mod(z + .3 * ax, 1.05) < .3), .9, 0)
    # the law's cloth: edged in brass, signed before
    c = on('loin')
    edge = c & ((ax > 1.08) & (ax < 1.34) | (np.abs(z - 9.9) < .2) & (ax < 1.34)) & (np.abs(y) > 1.5)
    over[edge] = 'brass'
    over[c & (y > 0) & bell_on(x, z - 15.4, .74)] = 'white'
    shift -= np.where(c & (z < 9.8), 1.3, 0)
    # a helm: a slotted mouth, a number at the brow
    m = on('mask') & (y > 0)
    over[m & (ax < 1.5) & (z > 34.9) & (z < 36.75) & (np.mod(x + .29, .58) < .3)] = 'ink'
    shift -= np.where(on('dome') & (np.abs(z - 36.2) < .15) & (y < 1.5), 1.2, 0)
    over[on('dome') & (np.abs(frame.rest_normal[..., 0]) > .8) & (np.abs(z - 40.1) < .55) & (np.abs(np.abs(y + .5) - .55) < .2)] = 'white'
    # a hired blade's: a number
    over[on('pot') & (y > 1.0) & (np.abs(z - 40.35) < .6) & ((np.abs(np.abs(x) - .5) < .2) | (np.abs(np.abs(x) - 1.2) < .2))] = 'white'
    # hose and boots
    h = on('hose')
    shift += np.where(h, (n1 - .5) * .9, 0) - np.where(h & (z < 11.3) & (np.mod(z + .35 * x, 1.25) < .3), .9, 0)
    shift += np.where(on('foot', 'shaft'), (n2 - .5) * 1.3, 0) - np.where(on('shaft') & (np.mod(z, 1.7) < .36), 1.2, 0)


def emblem_marks(frame, me, kind, c, A, U, k, outline, one_side, shift, over):
    """A skull's sockets, nose and teeth, an eagle's feathers; and a dark line about it on what it sits on, `one_side`: on the side it is on alone."""
    r = frame.rest
    u, v = exact.by(r - c, A) / k, exact.by(r - c, U) / k
    au = np.abs(u)
    if kind == 'skull':
        over[me & (exact.hypot((au - .42) / 1.05, v - .10) < .27 + .05 * (k < 1.6))] = 'ink'
        over[me & (au < .17) & (v < -.10) & (v > -.40)] = 'ink'
        over[me & (v < -.52) & (np.abs(np.mod(u + .165, .33) - .165) < .075)] = 'ink'
        shift[me & (v < -.40) & (v > -.54)] -= 1.6
        shift[me & (au > .62) & (v < .0)] -= 1.0
        shift[me & (v > .55)] += .9
        shift[me & (u > .5)] -= .7
    else:
        wing = me & (au > .20)
        if k > 2.5:                                                       # feathers, where there are texels for them
            shift[wing & (np.mod(v - .75 * au + .10, .31) < .12)] -= 2.4
            shift[me & (v < -.40) & (np.mod(u + .08, .26) < .09)] -= 2.0
            shift[me & (np.abs(au - .19) < .05) & (v < .40)] -= 2.6
        else:
            shift[wing & (v < .75 * au - .22)] -= 1.5
        shift[wing & (v > .75 * au + .12)] += 1.0
        shift[me & (v > .45) & (au < .5)] += .9
    away_ = exact.by(r - c, np.cross(A, U))
    near = (frame.part >= 0) & ~me & (np.abs(away_) < 3.2) & ((away_ > -.30) | (not one_side)) & (au < 1.6) & (np.abs(v) < 1.6)
    if near.any():
        d = np.where(near, outline(u, v) * k, 9.0)
        shift[near & (d < .42) & (d > -.2)] -= 1.9


def picture(frame, layers_of, over, jump=.55, line=OUT):
    """(rgba, normal) of the parts of layer `over`: its texels where they are
    foremost, with the ink its edge throws on what lies behind it."""
    names = [n.split('#')[0] for n in frame.names]
    true = frame.part
    for group in MERGED:                                           # one surface: no ink between its parts
        idx = [i for i, n in enumerate(names) if n in group]
        if len(idx) > 1:
            part = np.where(np.isin(true, idx), idx[0], frame.part)
            frame.part = part
    merged = frame.part

    def marks_of(f, n):
        f.part = true
        n = np.array(list(f.materials) + [''], dtype=object)[np.where(true >= 0, true, len(f.materials))]
        shift, over_ = paint(f, n)
        f.part = merged
        return shift, np.where(over_ == '', np.where(true >= 0, n, ''), over_)
    img, nrm, glow = ink.ink(frame, MATERIALS, line, paint=marks_of, jump=jump)
    frame.part = true
    if over is None:
        return img, nrm, glow
    mine_i = [i for i, l in enumerate(layers_of) if l in over]
    mine = np.isin(frame.part, mine_i)
    edge = ink.overlaps(frame, jump, mine_i) & ~mine
    view = frame.view_normal()
    ring = ink._ring(mine, np.where(mine[..., None], view, 0), frame.light) & ~frame.hit
    keep = mine | edge | ring
    out = np.where(keep[..., None], img, 0).astype(np.uint8)
    ink_px = (edge | ring)
    out[ink_px] = (*[int(line[i:i + 2], 16) for i in (1, 3, 5)], 255)
    n2 = np.where(keep[..., None], nrm, 0).astype(np.uint8)
    n2[ink_px] = (128, 128, 255, 255)
    return out, n2, glow & mine & ~ink_px


def pieces_of(on):
    """Labels and sizes of what hangs together, eight ways."""
    H, W = on.shape
    lab, par, old = np.zeros((H, W), np.int32), [0], []

    def find(i):
        while par[i] != i:
            par[i] = par[par[i]]
            i = par[i]
        return i
    for y in range(H):
        r, new = np.flatnonzero(np.diff(np.concatenate(([0], on[y].astype(np.int8), [0])))), []
        for a, b in zip(r[::2], r[1::2]):
            hit = [n for c, d, n in old if c <= b and d >= a]
            n = find(hit[0]) if hit else len(par)
            if not hit:
                par.append(n)
            for q in hit[1:]:
                par[find(q)] = n
            lab[y, a:b] = n
            new.append((a, b, n))
        old = new
    lab = np.array([find(i) for i in range(len(par))])[lab]
    return lab, np.bincount(lab.ravel(), minlength=len(par))


def swept_clean(img, most):
    """The picture without its specks: which texels go."""
    lab, n = pieces_of(img[..., 3] > 0)
    n[0] = 0
    gone = (n > 0) & (n <= most) & (n < n.max())
    return gone[lab]
