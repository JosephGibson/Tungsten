"""What people hold: each thing one model in its own terms, set in either hand, at
the hip or on the back by the same few lines, so what is in use and what is put
away are the same thing.

A thing's own terms: `a` along it, away from the hand; `b` its upper side, or
its edge; `c` across it. The fist closes about (0, 0, 0).
"""
import exact
import marks
import weaponmarks
from shapes import *

marks.THING = weaponmarks.weapon


class At:
    """Where a thing goes: `into` takes model points to the terms its place
    (`o`, `a`, `b`) is written in, `out` takes them back."""

    def __init__(self, solid, layer, into, out, o, a, b, k=(1., 1., 1.)):
        self.s, self.L, self.into, self.out = solid, layer, into, out
        A = unit(a)
        C = unit(cross(A, b))
        self.R, self.o, self.k = np.array((A, cross(C, A), C)), np.array(o, float), np.array(k, float)
        self.last = (None, None)

    def local(self, p):
        if self.last[0] is not p:
            self.last = (p, exact.by(self.into(p) - self.o, self.R.T) / self.k)
        return self.last[1]

    def there(self, v):
        return self.out(tuple(float(k) for k in self.o + exact.by(np.array(v, float) * self.k, self.R)))

    def add(self, name, fn, mat, c, r, group=None, blend=0.0):
        s = self.s
        s.n += 1
        lo, hi = float(self.k.min()), float(self.k.max())
        s.parts.append(Part(self.L, f'{name}#{s.n}', (lambda p: fn(self.local(p))) if lo == 1 else (lambda p: fn(self.local(p)) * lo), mat, group, blend, (self.there(c), r * hi), self.local))

    # the shapes, all square
    def box(self, name, a, b, c, mat, round_=.03, at=0.0):
        """From `a[0]` to `a[1]` along, `b` likewise up, `c` either side."""
        m, h = ((a[0] + a[1]) / 2, (b[0] + b[1]) / 2, at), ((a[1] - a[0]) / 2, (b[1] - b[0]) / 2, c)
        self.add(name, cornered(m, h, round_), mat, m, size(h) + .1)

    def bar(self, name, p0, p1, w, mat, w1=None, ratio=1.0, cut_=1.22):
        self.add(name, beam(p0, p1, w, w1, up=(0., 0., 1.), cut_=cut_, ratio=ratio), mat, mix(p0, p1, .5), size(minus(p1, p0)) / 2 + max(w, w1 or w) * 1.5)

    def plate(self, name, outline, half, mat, bevel=0.0, near=None, box=None):
        """An outline in (along, up), `half` thick to either side."""
        if box is None:
            A, B = [p[0] for p in outline], [p[1] for p in outline]
            box = (min(A), max(A)), (min(B), max(B))
        (a0, a1), (b0, b1) = box
        self.add(name, plate_of(outline, half, bevel, near), mat, ((a0 + a1) / 2, (b0 + b1) / 2, 0.0), size(((a1 - a0) / 2, (b1 - b0) / 2, half)) + .15)

    def disc(self, name, at, r, c1, mat, c0=0.0, sides=8):
        self.add(name, disc_of(at, r, c1, c0, sides), mat, (*at, 0.0), math.hypot(r * 1.12, c1) + .1)

    def tube(self, name, points, r, mat):
        P = np.array(points, float)
        m = (P.min(0) + P.max(0)) / 2
        self.add(name, cable(points, r), mat, tuple(m), float(np.sqrt(exact.total(exact.sq(P - m), -1)).max()) + r + .1)

    def scaled(self, about, k):
        """The same place, everything made in it `k` times its size about a point."""
        m = np.array(about, float) * (1 - k)
        to = At.__new__(At)
        to.__dict__.update(self.__dict__)
        to.o, to.k, to.last = self.o + exact.by(m * self.k, self.R), self.k * k, (None, None)
        return to

    def emblem(self, kind, c, across, up, size_, thick, mat):
        f, (A, U) = emblem(kind, c, across, up, size_, thick)
        self.add('k_' + kind, f, mat, c, math.hypot(size_ * 1.25, thick) + .1)
        self.s.bears(kind, c, A, U, size_, OUTLINES[kind])


def grip_of(self, thing, hold, s):
    """Where a thing is in its holder's own terms: (origin, along, up). A claw
    follows the forearm it is worn on."""
    if thing == 'claw':
        o = self.b.own_at(f'fore{s}', self.b.fist(s))
        a = unit(minus(o, self.b.own_at(f'fore{s}', ELBOW[s])))
        return o, a, (.9 * s, .35, .25) if abs(a[2]) > .6 else (.25 * s, -.2, .95)
    if thing == 'hammer' and hold.a is None or hold.a is None:
        return self.b.own_at(f'fore{s}', self.b.fist(s)), (0, .5, -.86), (0, .86, .5)
    return hold.origin(), hold.a, hold.b


def size_of(thing):
    """How large a thing is in its bearer's own terms: the champion is drawn larger, and what was made for others is smaller in their hand."""
    return 1.0 if BODY != 'giant' or thing.startswith(XL) or thing in MADE_FOR else 1 / SCALE


MADE_FOR = {'claw'}                                                       # what the champion has in no size but their own
BEATS = ('arc', 'claw', 'storm')                                          # what the lightning is loose on: three pictures, not one


def in_hand(self, thing, hold, s, beat=0, **more):
    face = self.b.face
    w, thing = size_of(thing), thing.removeprefix(XL)
    o, a, b = grip_of(self, thing, hold, s)
    if w != 1 and hold is not None and hold.a is not None:
        o = minus(hold.at, times(hold.a, hold.grip * w))
    k = {'beat': beat} if thing in BEATS else {}
    THINGS[thing](At(self, 'tool', face.back, face, o, a, b, (w,) * 3), **k, **more)
    return self


Held.in_hand = in_hand


# ---- put away: (bone, where the grip is, along, up). A side arm at the right hip, a blade at the left, what is long on the back
STOW = {
    'slugger': ('hips', (3.9, 3.3, 21.2), (.10, .02, -.99), (.42, .90, .06)),              # low on the front of the thigh, clear of the arm that hangs beside it
    'revolver': ('hips', (3.9, 3.3, 21.0), (.10, .02, -.99), (.42, .90, .06)),
    'beampistol': ('hips', (3.9, 3.3, 21.2), (.10, .02, -.99), (.42, .90, .06)),
    'knife': ('hips', (-1.1, 4.5, 22.3), (-.34, -.06, -.94), (-.92, .20, .32)),            # before the belly, its grip to the right hand
    'sword': ('hips', (-5.0, 1.8, 21.9), (-.10, -.60, -.79), (0, .79, -.60)),
    'duel': ('hips', (-4.9, 1.9, 22.1), (-.10, -.66, -.74), (0, .74, -.66)),
    'lantern': ('hips', (-4.3, 3.7, 22.5), (-.07, .06, -.99), (.65, .76, 0)),
    'longgun': ('chest', (3.2, -4.1, 26.6), (-.46, -.03, .89), (.89, 0, .46)),
    'beamgun': ('chest', (3.2, -4.1, 27.0), (-.46, -.03, .89), (.89, 0, .46)),
    'plasma': ('chest', (3.0, -4.3, 27.0), (-.46, -.03, .89), (.89, 0, .46)),
    'arc': ('chest', (2.6, -4.3, 27.2), (-.46, -.03, .89), (-.89, 0, -.46)),
    'gun': ('chest', (2.6, -4.3, 27.0), (-.46, -.03, .89), (-.89, 0, -.46)),
    'sawsword': ('chest', (4.6, -5.6, 35.4), (-.52, -.02, -.85), (.85, 0, -.52)),
    'sawaxe': ('chest', (-3.0, -5.4, 22.4), (.44, -.02, .90), (.90, 0, -.44)),
    'maul': ('chest', (2.4, -5.6, 25.4), (-.44, -.02, .90), (.90, 0, .44)),
    'storm': ('chest', (3.2, -6.4, 23.4), (-.44, -.02, .90), (.90, 0, .44)),
    'halberd': ('chest', (1.2, -5.0, 31.4), (-.32, -.02, .95), (-.95, 0, -.32)),
    'crozier': ('chest', (1.2, -4.8, 31.4), (-.32, -.02, .95), (-.95, 0, -.32)),
    'shield': ('chest', (0, -5.5, 27.8), (1, 0, 0), (0, 0, 1)),                              # its face outward
    'mace': ('hips', (4.3, 2.4, 20.9), (.12, .06, -.99), (.42, .90, .06)),
}
STOW.update({XL + t: v for t, v in STOW.items() if t != 'lantern'})
PISTOLS = {'slugger': (2.2, .0, 2.75, 1.02, 6.3), 'revolver': (.9, .3, 2.6, 1.06, 6.7), 'beampistol': (1.2, -1.3, 2.3, .82, 6.4)}          # a holster: from where, its two sides, how thick, to where


PISTOLS.update({XL + t: v for t, v in PISTOLS.items()})


def stowed(self, thing, s=1):
    """`s` -1: a second pistol, at the other hip."""
    L = 'st_' + thing + ('_l' if s == -1 else '')
    bone, o, a, b = STOW[thing]
    flip = lambda v: (v[0] * s, v[1], v[2])
    seg = self.b.seg[bone]
    if BODY == 'giant':                                                    # as far out as their girth is, and no wider for it
        k_, o_ = size_of(thing), widen(bone, np.array(flip(o), float))
        w = At(self, L, seg.back, seg, tuple(o_), flip(a), flip(b), (k_,) * 3)
    else:
        w = At(self, L, lambda p: self.q(bone, p), seg, flip(o), flip(a), flip(b))
    thing = thing.removeprefix(XL)
    THINGS[thing](w, **({'sheathed': True} if thing == 'sword' else {'beat': None} if thing in BEATS else {}))
    if thing in PISTOLS:
        a0, b0, b1, c, a1 = PISTOLS[thing]
        w.plate('w_holster', [(a0, b0), (a0, b1), (a1 - .6, b1), (a1, b1 - .8), (a1, b0 + .8), (a1 - .6, b0)], c, 'strap', .3)
        w.box('w_flap', (a0 - .1, a0 + .75), (b0 - .1, b1 + .1), c + .14, 'black')
        w.disc('w_stud', (a0 + .35, (b0 + b1) / 2), .34, c + .28, 'brass', c)
        w.box('w_band', (a1 - 2.0, a1 - 1.5), (b0 - .06, b1 + .06), c + .10, 'black')
    if thing == 'duel':
        w.plate('w_sheath', [(2.3, .74), (15.6, .56), (20.3, .1), (20.3, -.1), (15.6, -.56), (2.3, -.74)], .46, 'black', .12)
        for a0, a1 in ((2.3, 3.2), (8.4, 9.0)):
            w.box('w_band', (a0, a1), (-.84, .84), .58, 'brass')
        w.plate('w_tip', [(17.4, .60), (20.7, .3), (20.7, -.3), (17.4, -.60)], .54, 'brass', .1)
    if thing == 'knife':
        w.plate('w_sheath', [(1.3, .95), (5.8, .95), (8.4, -.1), (8.2, -.5), (6.8, -.85), (1.3, -.92)], .42, 'strap', .1)
        w.box('w_band', (1.4, 2.0), (-1.0, 1.04), .52, 'black')
    return self


Person.stowed = stowed


def on_ground(self, thing):
    """Put down at their left side, upright, where it is clear of someone sitting, kneeling or lying: in the ground's own terms."""
    face = self.b.face
    w = At(self, 'st_' + thing, face.back, face, (-11.0, 1.5, GROUND_AT[thing]), (0, 0, -1), (.8, .6, 0), (size_of(thing),) * 3)
    THINGS[thing.removeprefix(XL)](w)
    return self


GROUND_AT = {'lantern': 8.7}                                                # how high its grip is when it stands
Person.on_ground = on_ground
