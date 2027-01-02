"""The face, a man's and a woman's and each gone hollow: skin painted without colour, the neck a piece of its own, and the eyes, the
nostrils and the mouth a small picture no dye reaches, so that they are there on every skin."""
from hook import *
import exact
import skull as S

TOP = look.PALE[-1]
_l = lambda h: [((int(h[i:i + 2], 16) / 255) + .055) / 1.055 for i in (1, 3, 5)]
_s = lambda v: '#' + ''.join(f'{int(round(255 * min(1.0, max(0.0, exact.raised(v_, 1 / 2.2))))):02x}' for v_ in v)
_g = lambda h: [exact.raised(int(h[i:i + 2], 16) / 255, 2.2) for i in (1, 3, 5)]
SKINR = tuple(_s([a / b for a, b in zip(_g(h), _g(TOP))]) for h in look.PALE)               # a skin over its own lightest step
STUBR = tuple(_s([.56 * c + .44 * (.30 * v[0] + .59 * v[1] + .11 * v[2]) for c in v]) for v in ([a / b for a, b in zip(_g(h), _g(TOP))] for h in look.PALE))      # the same nearly half way to grey: where a razor went
FLUSH = tuple(_s([c * k for c, k in zip([a / b for a, b in zip(_g(h), _g(TOP))], (1.0, .76, .73))]) for h in look.PALE)                     # and redder: cold, drink and weather
made(skin=M(SKINR, 1.3, 5.0, .02, 2.0, gloss=.05), skin_=M(SKINR, .6, 4.2, .02, 2.0), stub=M(STUBR, 1.3, 5.0, .02, 2.0, gloss=.05), flush=M(FLUSH, 1.3, 5.0, .02, 2.0, gloss=.05))
LID, WHITE, FAR, IRIS, LINE, HOLE = '#1d1311', '#a39684', '#8b7f72', '#1b1518', '#38191a', '#2a1614'
LIP = {'man': '#5e302c', 'woman': '#6f3b38'}                               # the lower lip: undyed, so there is a mouth on the darkest skin


def face_of(kind):
    def build(self):
        d = lambda q: S.skull(q, kind)
        if abs(self.b.pose.lean) > 1:                                         # on their back the brow's far side stands before the nose: a bigger one
            n = S.FACE[kind]['nose']
            d = lambda q: smin(S.skull(q, kind), sdf.cone((0, 2.7, 38.7), (0, 3.60 + .34 * n, 37.72), .30, .36 + .14 * n)(q), .25)
        self.add(f'face_{kind}', 'fc', 'head', lambda q: d(q) * .92, 'skin', ((0, .7, 38.0), 5.0))
        return self
    return build


for kind_ in S.FACES_OF:
    adds('face', f'face_{kind_}')
    draws(Head, f'face_{kind_}')(face_of(kind_))


def razor(a, s):
    """The hairline of a shaven skull: gone back over the temples, over the ears, down to the nape. `a` how far round from ahead, `s` the side."""
    return exact.interp(a, [0, .35, .62, .90, 1.15, 1.40, 1.62, 1.95, 2.3, 3.15], [40.55, 40.75, 41.0, 40.2, 39.2, 38.55, 39.25, 38.6, 36.9, 36.5]) + .20 * exact.sin(8 * a + 2 * s)


@paints('fc')
def features(P):
    """Broad planes first, from the head's two masses; then each feature a step up or down where it lies, the lit side of a nose being
    the side the light is on in every facing drawn."""
    kind = P.frame.piece[5:]
    man, gaunt, full = kind.startswith('man'), 'gaunt' in kind, 'full' in kind
    view, lying = P.frame.view, P.frame.turn == 'lying'
    face, x, y, z, ax = P.on('fc'), P.x, P.y, P.z, P.ax
    n = S.form_normal(np.where(face[..., None], P.r, 1.0), kind)
    L = P.light_on('head', n)
    s = 1.0 + 4.1 * exact.raised(L, .85)
    front = face & (y > .5) & (P.n[..., 1] > -.2)
    ex, ez = S.EYE
    w = S.FACE[kind]['w']
    spot = lambda u, v, a, b: exact.hypot((ax - u) / a, (z - v) / b) < 1
    if view == 'e' and not lying:                                             # from the side the whole face is turned from the light: it keeps its planes, and its darks are for what lies under something
        s = np.where(face & (z < 38.1) & (y > -1.3), np.maximum(s, 2.1), s)
        s = np.where(face & (exact.hypot((y - .15) / .95, (z - 36.35) / .80) < 1), np.maximum(s, 3.05), s)      # the corner of the jaw
        s = np.where(face & (exact.hypot((y - 1.75) / .62, (z - 37.75) / .36) < 1), np.maximum(s, 3.05), s)     # the cheekbone
    s -= np.where(front & spot(ex - .05, ez + .12, .92, .62), 1.0 if man else .75, 0)           # the socket
    s -= np.where(front & spot(ex, ez + .62, .80, .22), .5 if man else .2, 0)                    # under the brow
    if man:
        s -= np.where(front & spot(ex - .72, ez + .66, .24, .24), 1.2, 0)                        # his brows are drawn together
    s += np.where(front & spot(ex + .55, ez - .95, .62, .40), .5 if man else .3, 0)              # the cheekbone
    lean_ = .24 * (z > 38.15) if kind == 'man_gaunt' else 0.0                                    # his was broken once
    nose = front & (z > 37.35) & (z < 39.0) & (ax < .30 + .16 * (39.0 - z))
    s += np.where(nose & (x > -.12 + lean_), .75, 0) - np.where(nose & (x <= -.12 + lean_), .60, 0)
    if view == 'se' and not lying:                                            # a row of skin between the nose and the mouth, or the two are one hole
        s = np.where(front & (ax < 1.0) & (z > 36.52) & (z < 37.36), np.maximum(s, 2.1), s)
    else:
        s -= np.where(front & (ax < .62) & (np.abs(z - 37.16) < .19), .6, 0)                    # under the nose
    s += np.where(front & (ax < .62) & (np.abs(z - 35.98) < .19), .8 if man else 0, 0)            # the lower lip; hers is a colour of its own
    s -= np.where(front & (ax < .60) & (np.abs(z - 35.62) < .17), .45, 0)
    s += np.where(front & (exact.hypot(x / .55, (z - 35.15) / .42) < 1), .5, 0)                     # the chin
    s -= np.where(face & (z < 35.0 + .30 * ax) & (y > 1.3), .7, 0)                              # the jaw's underside
    if man:
        s -= np.where(front & (ax > 1.42) & (z < 37.0) & (z > 35.2) & (y > 1.3), .45, 0)
        chin = face & (y > -.2) & (z < 36.86 - .55 * ramp(ax, .95, 1.5) + 1.5 * ramp(y, .9, .0) * (ax > 1.6)) & (z > 34.2)      # what he shaved this morning or did not
        s -= np.where(chin, {'man': .55, 'man_gaunt': .3}.get(kind, .45) * (.4 if view == 'e' else 1.0), 0)
        P.as_(chin, 'stub')
    if gaunt:
        s -= np.where(front & (exact.hypot((ax - 1.62 + .22 * (z - 36.6)) / .50, (z - 36.65) / .95) < 1), 1.25, 0)      # the cheek gone in
        s -= np.where(front & spot(ex, ez - .62, .72, .26), .8, 0)
        s -= np.where(face & (exact.hypot((y - 1.35) / .6, (z - 39.5) / .7) < 1) & (ax > 1.7), .7, 0)                # the temple
    if full:                                                                  # the crease between the chin and what is under it; the cheek round and lit
        fold = z - 34.92 - .22 * exact.sq(ax / 1.1)
        s -= np.where(face & (y > .2) & (np.abs(fold) < .20) & (ax < 1.75), 1.2, 0)
        s += np.where(face & (y > .2) & (fold < -.20), .75, 0)
        s += np.where(front & (exact.hypot((ax - 1.45) / .62, (z - 36.75) / .62) < 1), .5, 0)
        s -= np.where(front & (np.abs(ax - .66 - .40 * (37.4 - z)) < .20) & (z < 37.45) & (z > 36.35), .95, 0)       # from the wing of the nose to the corner of the mouth
        s -= np.where(front & spot(ex - .05, ez - .70, .62, .20), .8, 0)                          # a bag under each eye
        P.as_(front & ((exact.hypot(ax / .52, (z - 37.62) / .42) < 1) if man else False) | front & (exact.hypot((ax - 1.50) / .50, (z - 37.05) / .36) < 1), 'flush')
    if kind == 'woman_gaunt':
        P.as_(front & spot(ex, ez - .60, .74, .24), 'flush')                                      # she has not slept
    if lying:                                                                 # seen from below the chin: the jaw's edge from ear to ear, and the throat going away under it
        edge = P.n[..., 2] + .10 * (ax / 1.5)
        s += np.where(face & (z < 36.6) & (edge < -.18) & (edge > -.52), .55, 0)
        s -= np.where(face & (z < 36.6) & (edge <= -.52), 1.45, 0)
    if view in ('s', 'se') and not lying:                                     # where an ear meets the cheek
        s -= np.where(face & (np.abs(ax - 2.24 * w) < .19) & (z > 37.7) & (z < 38.85) & (y > -.6), 1.6, 0)
    a, sd = np.abs(exact.angle(x, y + .15)), np.sign(x)
    scalp = face & (z > razor(a, sd)) & (ax < 2.42 * w + .2)                 # what the razor left, on whoever has no hair to hide it
    s -= np.where(scalp, 1.0, 0)
    P.as_(scalp, 'stub')
    behind = face & (y < -.6)
    s -= np.where(behind & (exact.hypot((ax - 1.75) / .42, (z - 37.35) / .75) < 1), .8, 0)            # a hollow behind each ear
    s += np.where(behind & (ax < 1.45 - .5 * np.abs(z - 38.35)) & (np.abs(z - 38.35) < .42), .75, 0)       # the ridge over the nape, and its shade
    s -= np.where(behind & (ax < 1.30) & (np.abs(z - 37.45) < .32), .7, 0)
    s -= np.where(behind & (z < 35.95) & (ax < .22), .7, 0)                  # under it the furrow between two cords
    P.place[face] = s[face]


# the ear from the side, a texel at a time: r the rim in the light, open ahead, h the hollow, d its shadow on the cheek and the jaw's corner
EAR = {'e': ('.rrr.', 'rrhrd', 'rhh.d', 'rh.hd', '.rr.d', '.rd..')}
STEP_OF = {'r': 1, 'h': -1, 'd': -1}


def ear(E):
    """Set over the painted head by steps of its own ramp, so that it is one shape on any skin."""
    rows = EAR.get(E.facing)
    if not rows or E.name == 'lying':
        return
    w = S.FACE[E.piece[5:]]['w']
    x, y = E.texel('head', (2.6 * w, -.20, 38.45))
    x0, y0 = int(np.floor(x - 2)), int(np.floor(y - 2.5))
    ramp_ = [tuple(int(h[i:i + 2], 16) for i in (1, 3, 5)) for h in SKINR]
    at = lambda c: min(range(len(ramp_)), key=lambda i: sum(abs(int(a) - b) for a, b in zip(c, ramp_[i])))
    mid = at(E.img[y0 + 2, x0 + 4])                                         # the cheek beside it: what it is lighter and darker than
    for j, row in enumerate(rows):
        for i, k in enumerate(row):
            if k != '.' and 0 <= y0 + j < E.img.shape[0] and 0 <= x0 + i < E.img.shape[1] and E.img[y0 + j, x0 + i, 3]:
                E.put(x0 + i, y0 + j, SKINR[min(len(SKINR) - 1, max(0, mid + STEP_OF[k]))])


for kind_ in S.FACES_OF:
    ends(f'face_{kind_}')(ear)


_WAS = Person.neck


@draws(Person, 'neck')
def neck(self, L=None):
    if L:                                                                     # what an old piece asks for: its own, as it was
        return _WAS(self, L)
    self.add('neck', 'nk', 'chest', lambda q: np.maximum(S.neck_of(q), np.maximum(32.2 - q[..., 2], q[..., 2] - 36.9)) * .92, 'skin', ((0, -.3, 34.5), 3.0))
    return self


adds('neck', 'neck')


@paints('nk')
def throat(P):
    k = P.on('nk')
    P.dark(k & (P.z > 35.2), .8)
    P.dark(k & (P.ax < .16) & (P.y > 0) & (P.z < 34.6), .5)


# ---- the eyes and the mouth: a stamp a facing, set on whole texels
EYES = {   # facing: the eye at x > 0 and the one at x < 0, rows of letters
    'man': {'s': (('kkk', 'wiw'), ('kkk', 'fif')), 'se': (('kkk', 'wwi'), ('kk', 'fi')), 'e': (('kk', 'wi'), None)},
    'woman': {'s': (('kkkk', '.wiw'), ('kkkk', 'fif.')), 'se': (('kkkk', '.wwi'), ('kk', 'fi')), 'e': (('kkk', '.wi'), None)},
}


def eyes_of(sex):
    def build(self):
        self.add(f'eyes_{sex}', 'ey', 'head', lambda q: S.skull(q, sex) * .92, 'skin', ((0, .7, 38.0), 4.6))
        return self
    return build


def look_out(sex):
    def end(E):
        ink = {'k': LID, 'w': WHITE, 'f': FAR, 'i': IRIS}
        ex, ez = S.EYE
        down, flat = E.name == 'bowed', E.name == 'lying'
        for s in SIDES:
            at, n = S.on(ex * s, ez, sex), S.way(ex * s, ez, sex)
            if E.seen('head', n) < .12:
                continue
            if flat or down:                                                  # closed, or cast down: the lid's line alone
                E.line([E.texel('head', S.on((ex + o) * s, ez - .18 - .10 * (abs(o) > .3), sex)) for o in (-.5, 0, .5)], LID)
                continue
            rows = EYES[sex].get(E.facing)
            rows = rows and rows[0 if s == 1 else 1]
            if rows:
                E.stamp(E.texel('head', at), rows, ink, middle=((len(rows[0]) - 1) / 2, .5))
        m = [S.on(o, 36.33 - .05 * abs(o), sex) for o in ((-.55, 0, .55) if sex == 'man' else (-.45, 0, .45))]
        if E.seen('head', S.way(0, 36.9, sex)) > -.35:
            t = [E.texel('head', p) for p in m]
            if E.facing == 'e' and not flat:                                  # from the side two texels of it, from the edge in
                x, y = np.floor(t[1])
                for i in range(2):
                    E.put(x - i, y, LINE)
                    E.put(x - i, y + 1, LIP[sex])
            else:
                for a, b in zip(t, t[1:]):
                    E.line([a, b], LINE)
                if not down:
                    x, y = np.floor(t[1])
                    for i in ((-1, 0, 1) if sex == 'woman' and E.facing == 's' else (-1, 0)) if E.facing != 'e' else ():
                        E.put(x + i, y + 1, LIP[sex])
        if E.facing in ('s', 'se') and not down:
            for s in SIDES:
                p = S.on(.24 * s, 37.36 if flat else 37.55 if E.facing == 'se' else 37.42, sex)
                if (flat or E.seen('head', (.35 * s, .8, -.2)) > .05) and not (E.facing == 'se' and not flat and s == -1):      # turned, one is seen: two were a stain
                    E.put(*np.floor(E.texel('head', p)), HOLE)
        E.only()
    return end


for sex_ in ('man', 'woman'):
    adds('eyes', f'eyes_{sex_}')
    draws(Head, f'eyes_{sex_}')(eyes_of(sex_))
    ends(f'eyes_{sex_}')(look_out(sex_))
