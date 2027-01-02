"""Heads of hair, each with its brows, painted without colour. A style is where its locks run, where its line is and what hangs."""
import exact
from hairs import *


def line_short(a, s):
    """Off the brow, down before the ear, clear over it, and to the nape."""
    return exact.interp(a, [0, .55, .92, 1.08, 1.26, 1.40, 1.55, 1.98, 2.20, 2.45, 3.15], [40.15, 40.05, 39.7, 38.1, 37.9, 38.95, 39.15, 38.95, 37.5, 36.6, 36.3])


def on_skin(E):
    """The texels of ink a head of hair lays on the face below it."""
    fr = E.frame
    skin = np.array([n.startswith('u skull') for n in fr.names] + [False])[np.where(fr.part >= 0, fr.part, len(fr.names))]
    ink_ = (E.img[..., 3] > 0) & (E.img[..., :3] == [int(look.OUT[i:i + 2], 16) for i in (1, 3, 5)]).all(-1)
    return ink_ & skin


def soft_edge(E, step=1):
    """Hair drawn back from the brow grows out of the skin: its edge there is its own dark step, not ink."""
    m = on_skin(E)
    hair = (E.img[..., 3] > 0) & ~m & (E.img[..., :3] != [int(look.OUT[i:i + 2], 16) for i in (1, 3, 5)]).any(-1)
    by = np.zeros_like(hair)
    for dy, dx in ((0, 1), (0, -1), (1, 0), (-1, 0)):
        by |= np.roll(hair, (dy, dx), (0, 1))
    E.img[m & by, :3] = [int(STRAND[step][i:i + 2], 16) for i in (1, 3, 5)]
    E.img[m & ~by] = 0                                                         # one texel of it, and the skin beyond
    E.nrm[m & ~by] = 0


# ---- swept: parted on the right, a forelock thrown over to the left in points, close at the sides
PART = .95
swept_c = lambda q: thrown(q, PART)
SWEPT = lobes(CAP, NAPE, ((-.35, 1.10, 40.12), (1.95, 1.60, 1.42)), ((-.1, -.35, 39.95), (2.20, 1.85, 1.62)), k=.6)


def swept_line(a, s):
    """High at the parting, in points over the far brow, close before the ear."""
    z = line_short(a, s)
    z = z + np.where(s < 0, -.42 * exact.exp(-exact.sq((a - .60) / .42)), .60 * exact.exp(-exact.sq((a - .42) / .30)))
    return z - .42 * exact.exp(-exact.sq((a * s - .02) / .17)) - np.where((s < 0) | (a < .30), points_(a, s, .29, .35, 1.25, 21.0, -1), points_(a, s, .30, .0, .35, 22.0)) * (a < 1.10) - points_(a, s, .30, .1, .8, 23.0) * (a > 2.15)


@draws(Person, 'hair_swept')
def swept(self):
    under_head(self, core=abs(self.b.pose.lean) > 1)                              # on their back the neck hides what is behind it
    def lift(q):
        k = np.floor(swept_c(q) / WIDE)
        top = ramp(q[..., 2], 39.2, 40.8)
        return .16 * top + .30 * (hash_(k, 5.0) - .4) * top
    locks_ = (((.30, -1.7, 40.85), (-.75, -2.55, 40.75), .36),                             # one at the crown, thrown the forelock's way: two stood up like a cat's ears on a bowed head
              ((1.05, -1.75, 36.4), (1.62, -2.35, 35.35), .36), ((-.75, -1.95, 36.2), (-.95, -2.55, 35.0), .36), ((-1.5, 2.0, 40.6), (-2.35, 2.15, 39.15), .40))
    self.add('hair_swept', 'h_swept', 'head', lambda q: scalp(q, .20, swept_line, swept_c, lift=lift, uneven=.3, shape=lambda q: tufts(q, SWEPT(q), *locks_)), 'strand', ((0, -.1, 38.7), 4.7))
    return self


@paints('h_swept')
def _(P):
    strands(P, ('h_swept',), swept_c, part_line=lambda r: (np.abs(r[..., 0] - PART) < .19) & (r[..., 2] > 40.1) & (r[..., 1] > -1.2) & (r[..., 1] < 2.3), rough=.6 if P.frame.turn == 'bowed' else 1.0)
    P.dark(P.on('h_swept') & (P.ax > 1.95) & (P.z < 39.4), .7)                                            # clipped close over the ears


# ---- cropped: close and flat on top, a soldier's or a worker's, drawn back at the temples
def crop_c(q):
    return exact.angle(q[..., 0], q[..., 2] - 37.2) * 2.9 + .12 * q[..., 1] + 20


CROPPED = lambda q: S.smax(cap_(q), q[..., 2] - 41.72, .45)


def crop_line(a, s):
    return line_short(a, s) + .62 * exact.exp(-exact.sq((a - .62) / .24)) - .15 * exact.exp(-exact.sq(a / .25)) + .35 * (a > 1.9) * (a < 2.6) - points_(a, 1, .21, .05, .55, 31.0) * ((a < .95) | (a > 2.3))


@draws(Person, 'hair_cropped')
def cropped_(self):
    under_head(self, core=abs(self.b.pose.lean) > 1)                              # on their back the neck hides what is behind it
    flat = abs(self.b.pose.lean) > 1                                             # a row of it stands over the brow, or from below the chin there is none
    line = (lambda a, s: crop_line(a, s) - .50 * ramp(a, 1.0, .6)) if flat else crop_line
    self.add('hair_cropped', 'h_crop', 'head', lambda q: scalp(q, .12, line, crop_c, wide=.62, deep=.05, uneven=.15, shape=CROPPED, lift=(lambda q: .30 * ramp(q[..., 1], 1.0, 2.0)) if flat else None), 'strand', ((0, 0, 38.7), 4.2))
    return self


@paints('h_crop')
def _(P):
    on = strands(P, ('h_crop',), crop_c, wide=.62, base=.35, span=2.7, gloss=.5)
    side = on & (P.z < 39.55 + .35 * exact.sin(P.y * 2.1))
    P.dark(side, .55)                                                                                     # clipped to the skin at the sides


# ---- long: parted in the middle, behind the shoulders, a lock before each
PARTED = .17                                                               # half a texel off the middle: one texel wide


def long_c(q):
    """Across the crown from the parting, then down beside the face: there a lock keeps its place round the head."""
    a, s = round_(q)
    over = flow(q, PARTED, back=.12) - 40
    beside = (2.75 - 3.4 * a) * np.where(q[..., 0] < PARTED, -1, 1)
    k = ramp(q[..., 2], 40.7, 39.4) * ramp(a, 1.55, 1.1)
    return over + (beside - over) * k + 23.44                             # so numbered that a deep one runs down either side of the face


LONG = lobes(((.44, -.12, 38.75), (2.26, 2.74, 2.70)), ((-.44, -.12, 38.75), (2.26, 2.74, 2.70)), ((0, -.9, 38.0), (2.35, 2.1, 3.2)), k=.35)


def fall_c(q):
    """A lock's number down the back and beside the face: the crown's own numbers (`long_c`), so a lock runs from the crown to the hem."""
    a, s = round_(q)
    return 23.44 + np.where(q[..., 0] < 0, -1, 1) * (5.33 - 2.75 * a - 3.68 * (a < 1.55)) + .18 * exact.sin(q[..., 2] * .9 + a * 3)


def lock_of(q):
    """From the crown's numbering into the fall's, between the ear and the nape."""
    t = ramp(q[..., 2], 38.6, 36.2)
    return long_c(q) * (1 - t) + fall_c(q) * t


def long_line(a, s):
    return exact.interp(a, [0, .30, .60, .78, .94, 1.08, 1.28, 3.15], [40.35, 40.15, 39.75, 39.15, 37.9, 36.4, 35.4, 35.0])


def hung(q, half, low=29.6):
    """The fall of long hair: flush with the crown where it leaves it, out at the cheekbone, in once on the way down, its hem in points."""
    z = q[..., 2]
    a, s = round_(q)
    out = .16 * exact.exp(-exact.sq((z - 37.2) / 1.2)) - .20 * exact.exp(-exact.sq((z - 34.3) / .55))
    hem = .95 * np.abs(exact.sin(2.3 * a * s + .7)) + .5 * (s > 0) * (a > 2.4)
    return np.maximum(fall(q, 38.3, low, fall_c, half, r=(2.36, 2.36), spread=(.70, 1.12), uneven=.5) - out, low + hem - z)


long_half = lambda t: exact.interp(t, [0, .3, .62, .8, 1], [1.22, 1.18, 1.45, 2.0, 2.1])


@draws(Person, 'hair_long')
def long_(self):
    under_head(self, core=True)
    lift = lambda q: .10 * ramp(q[..., 2], 39.3, 41.0) - .15 * exact.exp(-exact.sq((q[..., 0] - PARTED) / .20)) * ramp(q[..., 2], 40, 41) * ramp(q[..., 1], -.9, -.2) - .16 * ramp(q[..., 2], 37.4, 36.0)
    self.add('hair_long', 'h_long', 'head', lambda q: scalp(q, .30, long_line, lock_of, lift=lift, uneven=.35, shape=LONG), 'strand', ((0, 0, 38.4), 4.6), 'h', .5)
    self.add('hair_long', 'h_fall', 'chest', lambda p: hung(nape(self, p), long_half), 'strand', ((0, -.6, 33.8), 6.8), 'h', .5, free=True)
    a, b, c = (2.32, .62, 36.4), (2.55, 1.25, 34.2), (2.10, 2.15, 31.2)           # one lock forward over a shoulder
    self.add('hair_long', 'h_lock', 'chest', lambda p: (lambda q: np.minimum(sdf.cone(a, b, .52, .50)(q), sdf.cone(b, c, .50, .16)(q)) * .9)(nape(self, p)), 'strand', ((2.1, 1.7, 34.1), 3.6), 'h', .3, free=True)
    return self


joined('h_long', 'h_fall', 'h_lock')


@paints('h_long', 'h_fall', 'h_lock')
def _(P):
    strands(P, ('h_long', 'h_fall', 'h_lock'), lock_of, part_line=lambda r: (np.abs(r[..., 0] - PARTED) < .17) & (r[..., 2] > 40.2) & (r[..., 1] > -1.4), rough=.7 if P.frame.turn == 'bowed' else 1.0, sheet=(39.6, 37.4))
    P.dark(P.on('h_fall') & (P.z < 32.5), .5)


# ---- pinned: drawn back to a knot, two wisps left out
def pinned_c(q):
    """Every lock runs from the hairline up and back to the knot."""
    return exact.angle(q[..., 0] - .1, .55 * (q[..., 2] - 38.0) + .45 * np.maximum(1.2 - q[..., 1], 0)) * 2.5 + 20


KNOT = (.10, -2.72, 39.92)
FLAT = (1.24, .80, 1.12)                                                   # its half widths: wound flat against the crown


@draws(Head, 'hair_pinned')
def pinned_(self):
    under_head(self)
    line = lambda a, s: exact.interp(a, [0, .28, .55, .80, 1.02, 1.22, 1.42, 1.60, 1.98, 2.20, 2.45, 3.15], [41.20, 41.05, 40.55, 39.75, 38.75, 38.55, 39.1, 39.2, 38.95, 37.5, 36.7, 36.3]) - points_(a, s, .33, .0, .38, 41.0) * (a < 1.1)
    wisps = (((.55, -1.75, 36.7), (.95, -2.25, 35.5), .26), ((-.75, -1.7, 36.7), (-.65, -2.3, 35.75), .24))
    flat = abs(self.b.pose.lean) > 1                                             # on their back a row of it stands over the brow, or from below the chin they are bald
    line_ = (lambda a, s: line(a, s) - .85 * ramp(a, 1.0, .5)) if flat else line
    self.add('hair_pinned', 'h_pin', 'head', lambda q: scalp(q, .20, line_, pinned_c, uneven=.12, deep=.08, lift=lambda q: (.34 if flat else -.12) * ramp(q[..., 1], 1.0, 2.2), shape=lambda q: tufts(q, S.E_(*CAP)(q), *wisps)), 'strand', ((0, 0, 38.7), 4.2), 'h', .2)
    ball = lambda q: S.E_(KNOT, FLAT)(q)
    from_behind = float(exact.by(exact.by(np.array(self.b.seg['head'].m), np.array([0.0, 1.0, 0.0])), np.array(sdf.TOWARD))) < -.1
    self.add('hair_pinned', 'h_knot' if from_behind else 'h_knot_', 'head', lambda q: (ball(q) - .10 * np.abs(exact.sin(2.2 * exact.angle(q[..., 0] - KNOT[0], q[..., 2] - KNOT[2]) + 1.4 * exact.hypot(q[..., 0], q[..., 2] - KNOT[2])))) * .85, 'strand', (KNOT, 1.7))
    return self


joined('h_pin', 'h_knot', 'h_knot_')                                       # over the crown it is one with the rest; where it is seen lying on it, a ring of the hair's own dark goes round it


@paints('h_pin', 'h_knot', 'h_knot_')
def _(P):
    strands(P, ('h_pin',), pinned_c, gloss=.8, rough=.7 if P.frame.turn == 'bowed' else 1.0)
    k = P.on('h_knot', 'h_knot_')
    tw = np.abs(exact.sin(2.2 * exact.angle(P.x - KNOT[0], P.z - KNOT[2]) + 1.4 * exact.hypot(P.x, P.z - KNOT[2])))
    P.light(k & (tw > .75), .8)
    P.dark(k & (tw < .35), 1.1)
    if P.on('h_knot').any() or P.frame.turn == 'bowed':
        by = lambda m, *at: np.any([np.roll(m, (dy, dx), (0, 1)) for dy, dx in at], axis=0)
        rest = P.on('h_pin')
        P.place[rest & by(k, (1, 0), (0, 1), (1, 1), (2, 0), (2, 1), (1, 2))] = .15                        # two texels of shade on the side away from the light
        P.place[rest & by(k, (-1, 0), (0, -1)) & ~by(k, (1, 0), (0, 1))] = .7
        P.light(k & by(~k, (1, 0), (0, 1)), .9)                                                            # and its own lit rim
    else:
        P.dark(k & (P.y > KNOT[1] + .35), 1.2)                                                           # its own shade where it lies on the crown


def wisp(E):
    """The brow's edge without ink, and before each ear a hair or two that came loose: a line of texels, bent once."""
    soft_edge(E)
    free = np.ones(E.img.shape[:2], bool)
    if E.seen('head', (0, -1.0, .1)) > .15:                                      # the pin through the knot: its two ends
        for p, q in (((-1.05, -3.3, 40.75), (-1.75, -3.3, 41.15)), ((1.15, -3.3, 39.45), (1.95, -3.3, 38.95))):
            E.line([E.texel('head', p), E.texel('head', q)], STRAND[4], free)
    if E.name != 'lying':
        for s, z in ((1, 36.75), (-1, 37.35)):
            if E.seen('head', (.94 * s, .34, 0)) > .02:
                E.line([E.texel('head', p) for p in ((2.12 * s, 1.42, 38.95), (2.44 * s, 1.22, 38.0), (2.20 * s, 1.50, z))], STRAND[2 if s == 1 else 1], free)
    shut(E)


# ---- a beard: full, to the collar, its moustache over the mouth's corners
def beard_c(q):
    return exact.angle(q[..., 0], q[..., 1] + .4) * 2.9 + 20


@draws(Person, 'beard_full')
def beard(self, L='beard_full'):
    under_head(self, core=True)
    def body(q):
        x, y, z = np.abs(q[..., 0]), q[..., 1], q[..., 2]
        g, k = locks(beard_c(q), 1.05)
        d = smin(smin(S.E_((0, 1.62, 35.5), (1.90, 1.48, 1.75))(q), sdf.cone((0, 1.75, 35.0), (.05, 2.15, 32.9), 1.30, .55)(q), .6), S.E_((0, .95, 36.7), (2.24, 2.02, 1.55))(q), .7)
        d = smin(d, sdf.capsule((2.30, .88, 39.3), (2.12, 1.05, 36.8), .34)(np.stack([x, y, z], -1)), .35) - .10 * (g - .6)      # a sideburn, from the hair at the temple down into it
        top = 36.42 + .30 * ramp(x, .55, 1.3) + 1.15 * ramp(x, 1.35, 2.0) + 2.2 * ramp(y, 1.45, 1.15) * (x > 1.75)        # up to the moustache, up the cheek, and to the temple
        return np.maximum(np.maximum(d, z - top), 32.55 + 1.35 * hash_(k, 2.0) + .55 * x - z) * .85
    self.add(L, 'b_full', 'head', body, 'strand', ((0, 1.4, 35.9), 4.2))
    for s in SIDES:
        self.add(L, 'b_lip', 'head', sdf.cone((.18 * s, S.front(.18, 36.86) + .02, 36.86), (1.12 * s, S.front(1.1, 36.2) + .05, 36.12), .30, .20), 'strand', ((.6 * s, 2.7, 36.5), 1.0), 'l', .1)
    return self


@paints('b_full', 'b_lip')
def _(P):
    on = strands(P, ('b_full', 'b_lip'), beard_c, wide=1.05, base=1.85, span=1.9, gloss=.0, rough=1.15)
    P.dark(on & (P.z < 33.9), .5)
    P.dark(P.on('b_full') & (P.ax < .16) & (P.z < 35.4), .8)
    P.light(on & (np.abs(P.ax - .52) < .16) & (P.z < 36.9) & (P.z > 33.6), .8)                            # two paler strands, from the moustache down


joined('b_full', 'b_lip')
adds('beard', 'beard_full')


@ends('beard_full')
def mouth_(E):
    """The mouth in it: one row of its own darkest step."""
    if E.facing in ('s', 'se') and E.name == 'up':
        E.line([E.texel('head', S.on(o, 36.34)) for o in (-.52, 0, .52)], STRAND[0])


listing.NEEDS_CHEST.append('beard_full')


# ---- its lower half again, for whoever has a hood on: it hangs out over the roll. The same texels, so that no edge shows between the two
@draws(Person, 'hang_full')
def hang_full(self):
    return beard(self, 'hang_full')


adds('beard', 'hang_full', cut=('under',))
listing.NEEDS_CHEST.append('hang_full')


@ends('hang_full')
def _(E):
    fr = E.frame
    keep = fr.hit & (fr.rest[..., 2] < 35.35) & (np.abs(fr.rest[..., 0]) < 1.6)
    near_ = np.any([np.roll(keep, (dy, dx), (0, 1)) for dy in (-1, 0, 1, 2) for dx in (-1, 0, 1, 2)], axis=0)
    ink_ = (E.img[..., :3] == [int(look.OUT[i:i + 2], 16) for i in (1, 3, 5)]).all(-1)
    gone = ~(keep | near_ & ink_)
    E.img[gone], E.nrm[gone], E.glow[gone] = 0, 0, False


# ---- what shows under a hat: close to the skull where a hat sits, itself below that
def under(name, line, c, more=None, chest=False, off=.34, half=None, low=29.6):
    def build(self):
        under_head(self, core=chest, ears=half is not long_half)
        self.add(name, 'u_' + name, 'head', tucked(line, c, off), 'strand', ((0, 0, 38.6), 4.2), 'h', .4)
        if chest:
            self.add(name, 'uf_' + name, 'chest', (lambda p: hung(nape(self, p), half, low)) if half is long_half else (lambda p: fall(nape(self, p), 37.4, low, fall_c, half)), 'strand', ((0, -.6, 33.8), 6.8), 'h', .5, free=True)
        if more:
            more(self)
        return self
    draws(Person if chest else Head, name)(build)
    joined('u_' + name, 'uf_' + name)
    paints('u_' + name, 'uf_' + name)(lambda P: strands(P, ('u_' + name, 'uf_' + name), lambda r: lock_of(r) if half is long_half else np.where(r[..., 2] > 37.6, c(r), fall_c(r)) if chest else c(r)))
    adds('hair', name)
    ends(name)(shut)
    if chest:
        listing.NEEDS_CHEST.append(name)


def knot_low(self):
    self.add('under_tied', 'u_under_tied', 'head', lambda q: S.E_((0, -2.95, 37.2), (1.05, .85, 1.0))(q), 'strand', ((0, -2.95, 37.2), 1.4))


@draws(Head, 'hair_bald')
def bald(self):
    """None but the brows."""
    under_head(self)
    self.add('hair_bald', 'h_none', 'head', lambda q: S.skull(q, 'man') + .02, 'strand', ((0, .7, 38.0), 4.6))
    return self


def shut(E):
    """The brows, last, on every head of hair; and none of the skull a bald one was painted on."""
    if E.piece == 'hair_bald':
        E.img[:], E.nrm[:] = 0, 0
    brows(E)


adds('hair', 'hair_pinned', 'hair_bald')
adds('hair', 'hair_swept', 'hair_cropped', 'hair_long', cut=('under',))
listing.NEEDS_CHEST.extend(('hair_swept', 'hair_cropped', 'hair_long'))
ends('hair_swept', 'hair_cropped', 'hair_bald', 'hair_long')(shut)
ends('hair_pinned')(wisp)
under('under_short', line_short, swept_c)
under('under_long', long_line, long_c, chest=True, half=long_half, off=.36)
under('under_mane', line_short, swept_c, chest=True, half=lambda t: 1.95 + 0 * t, off=.30, low=29.9)          # short but for what goes down the back
under('under_tied', lambda a, s: exact.interp(a, [0, .5, .85, 1.15, 1.45, 1.9, 2.3, 3.15], [40.3, 40.1, 39.6, 38.7, 38.75, 37.7, 36.8, 36.5]), pinned_c, more=knot_low, off=.24)


# ---- what hangs out below a coif, which is tied over the skull alone
part_of('fall_long', Person.under_long, 'under_long', 'u_under_long')
part_of('fall_mane', Person.under_mane, 'under_mane', 'u_under_mane')
