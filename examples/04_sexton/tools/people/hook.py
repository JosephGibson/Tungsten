"""How a model joins the painter. Each file of `models/` draws one thing, or a
few alike, and is loaded in the order of their names once the painter's own
lists stand, at the end of `bake.py`; `lib_*.py` there hold what a few share.

A model starts `from hook import *` and uses:
- `@draws(Person, 'smock')` over the function that builds it (Person, Head or
  Held; a list of names for the same function);
- `@paints('smk', 'smk_skirt')` over the function that marks those parts,
  called as fn(P): a `Paint` below;
- `joined('smk', 'smk_skirt')`: parts with no ink between them;
- `made(name=M(...))`: a material;
- `adds('hair', 'hair_swept', ...)`: a piece of a kind the painter knows;
- `things('brickclub', 'M', ...)`: a thing for a hand;
- `ends('mace')`: what is set on the finished picture, texel by texel;
- `leans('bare_arm')`: another model this one's pictures come from too, where
  it does not import it.
Part names are the file's own, so that no other file's mark falls on them.
`SOURCE` says which models a piece's pictures come from (`store.py`).
"""
import exact
import importlib
import pathlib
import sys
import numpy as np
import listing
import look
import marks
from solid import *
from look import *
from folk import *
from pieces import *
from toolkit import ink, sdf

MODELS = pathlib.Path(__file__).resolve().parent / 'models'
MODELLED, FIELD, _PAINT, _LAST = set(), {}, [], {}                           # the pieces with a model of their own; what a builder left for its marks
SOURCE, _FILE, _LEANS = {}, [None], {}                                   # a piece: the models its pictures come from


def things(name, kind, stow=None, xl=False):
    """Over a function that builds a held thing, fn(w), an `At` (`arms.py`): `kind` whose holds it is used by, `stow` where it is put away. `xl`: only
    the champion has it, made to their size."""
    def keep(fn):
        as_ = XL + name if xl else name
        listing.THINGS[name], listing.KIND[as_] = fn, kind
        named(as_)
        own = listing.holds_of(as_)
        listing.HELD[as_] = tuple(dict.fromkeys(own + tuple(listing.worn_hold(h, as_, b) for b in ('man_lean', 'giant') for h in own)))
        if stow:
            n = 'st_' + as_
            named(n)
            listing.STOW[as_] = stow
            for of in (listing.ST_BELT, listing.BELT) if stow[0] == 'hips' else (listing.ST_BACK, listing.BACK):
                of.append(n)
            listing.HUNG.append(n)
        return fn
    return keep


def draws(cls, *names):
    def keep(fn):
        for n in names:
            setattr(cls, n, fn)
            named(n)
            half, _, what = n.partition('_')                              # an arm's pictures are its two halves on either side, a leg's either side
            if cls is Person and half in ('arm', 'leg'):
                for d in 'rl':
                    named(f'{n}_{d}')
                    if half == 'arm':
                        named(f'hand_{what}_{d}')
        return fn
    return keep


def named(n):
    MODELLED.add(n)
    if _FILE[0]:
        SOURCE[n] = tuple(dict.fromkeys(SOURCE.get(n, ()) + (_FILE[0],)))


def leans(*models):
    """Names other models whose methods this one's builders call, so that its pictures are drawn again when one of them changes."""
    _LEANS.setdefault(_FILE[0], []).extend(models)


def ends(*names):
    """Over a function called last on a piece's picture, as fn(E), an `End`: what is set texel by texel."""
    def keep(fn):
        for n in names:
            _LAST[n] = fn
            named(n)
        return fn
    return keep


def paints(*parts):
    def keep(fn):
        _PAINT.append((set(parts), fn))
        return fn
    return keep


def joined(*parts):
    marks.MERGED += (tuple(parts),)


def made(**materials):
    look.MATERIALS.update(materials)


def adds(kind, *names, **more):
    """Lists a new piece (`listing.py`). Kinds: wear, chest, back, belt, hat, mask, graft, face, eyes, hair, beard, scar, neck, pad, limb; `arm` and
    `leg`, either side of each name, built by `Person.arm_<name>(s, cuffed)` and `Person.leg_<name>(s)`. `metal=False`: it keeps its own colours, no dye
    reaches it."""
    a = listing
    for n in names:
        new = (n,)
        if kind == 'arm':
            a.BARE += [f'{n}_{d}' for d in 'rl']
            new = [f'{k}_{n}_{d}' for d in 'rl' for k in ('arm', 'hand')]
            a.LIMBS += new
        elif kind == 'leg':
            a.LEGS += [f'{n}_{d}' for d in more.get('sides', 'rl')]
            new = [f'leg_{n}_{d}' for d in more.get('sides', 'rl')]
            a.FOLLOW += new
        elif kind == 'limb':
            a.LIMBS.append(n)
        elif kind == 'pad':
            a.PADS.append(n)
        elif kind == 'wear':
            a.WEAR.append(n)
            a.FOLLOW.append(n)
        else:
            a.HUNG.append(n)
            if kind in ('chest', 'back', 'belt'):
                {'chest': a.CHEST, 'back': a.BACK, 'belt': a.BELT}[kind].append(n)
            elif kind in ('hat', 'mask', 'graft'):
                {'hat': a.HATS, 'mask': a.FACES, 'graft': a.GRAFTS}[kind][n] = more.get('layer', {'graft': n}.get(kind, kind))
            else:
                {'face': a.SKIN, 'neck': a.SKIN, 'hair': a.HAIRY, 'beard': a.HAIRY, 'scar': a.INKED, 'eyes': a.EYED}[kind].append(n)
                a.NEAR_HEAD[n] = (n, more.get('cut', ('under',) if kind in ('hair', 'beard') else ()))
        if not more.get('metal', True):
            a.OWN_COLOUR.extend(new)
        for q in new:
            named(q)


class Paint:
    """What a file's marks are made with. `x y z` a texel's place on the part at rest; `n` its way out there; `shift` steps along its
    ramp to add to; `over` a material in place of its own; `on(*parts)` the texels of some parts; `field(name)` what the builder left for it."""

    def __init__(self, frame, base, on, shift, over):
        self.frame, self.base, self.on, self.shift, self.over = frame, base, on, shift, over
        r = self.r = frame.rest
        self.x, self.y, self.z = r[..., 0], r[..., 1], r[..., 2]
        self.ax = np.abs(self.x)
        self.n, self.hit, self.key = -frame.rest_normal, frame.hit, frame.key        # `marks.own_normal` points inward
        self.place = np.full(base.shape, np.nan)                              # a step of the ramp said outright, whatever the light makes it

    def field(self, name, default=0.0):
        """A builder's own measure on its parts, by `FIELD[part's full name] = {name: fn(world points)}`."""
        out = np.full(self.base.shape, float(default))
        for i, full in enumerate(self.frame.names):
            f = FIELD.get(full, {}).get(name)
            if f is not None:
                m = self.frame.part == i
                if m.any():
                    out[m] = f(self.frame.point[m])
        return out

    def dark(self, where, steps=1.0):
        self.shift -= np.where(where, steps, 0)

    def light(self, where, steps=1.0):
        self.shift += np.where(where, steps, 0)

    def as_(self, where, material):
        self.over[where] = material

    def light_on(self, bone, normals, wrap=.45):
        """How lit a surface facing `normals` at rest would be, 0 to 1, under this one's own shadow: a form's broad light, whatever is carved in it."""
        w = exact.by(normals, np.array(self.frame.bones.seg[bone].m).T)
        d = np.clip((exact.by(w, np.array(self.key)) + wrap) / (1 + wrap), 0, 1)
        return d * (.62 + .38 * self.frame.shadow) * (.6 + .4 * self.frame.occlusion)

    def fbm(self, scale, seed=0):
        return ink.fbm(self.r, scale, seed)

    def noise(self, p, scale, seed=0):
        return ink.noise(p, scale, seed)


class End:
    """A piece's finished picture, for what is set texel by texel: `texel(bone, p)` where a rest point falls in it; `seen(bone, n)` how
    squarely a rest direction faces the viewer, -1 to 1; `put`, `stamp` and `line` set texels of one colour; `only()` leaves
    nothing but those."""

    def __init__(self, piece, name, facing, solid, frame, img, nrm, glow, x0, y0):
        self.piece, self.name, self.facing, self.s, self.frame = piece, name, facing, solid, frame
        self.img, self.nrm, self.glow, self.x0, self.y0 = img, nrm, glow, x0, y0
        self.was, self.set = img.copy(), np.zeros(img.shape[:2], bool)
        self.anchor = solid.room[1]

    def texel(self, bone, p):
        x, y = screen(self.s.b.at(bone, p))
        return (x + self.anchor[0]) * TEX - self.x0, (y + self.anchor[1]) * TEX - self.y0

    def seen(self, bone, n):
        m = np.array(self.s.b.seg[bone].m)
        return float(exact.by(exact.by(m, np.array(unit(n))), np.array(sdf.TOWARD)))

    def put(self, x, y, colour, on=None):
        """One texel, and only where the piece is (`on`: where else it may go)."""
        x, y = int(x), int(y)
        if 0 <= y < self.img.shape[0] and 0 <= x < self.img.shape[1] and (self.frame.hit[y, x] if on is None else on[y, x]):
            self.img[y, x] = (*[int(colour[i:i + 2], 16) for i in (1, 3, 5)], 255)
            self.set[y, x] = True

    def stamp(self, at, rows, legend, middle=None, on=None):
        """Rows of letters laid with their middle at texel `at`; a space or a dot leaves what is there."""
        w = max(len(r) for r in rows)
        mx, my = middle if middle else ((w - 1) / 2, (len(rows) - 1) / 2)
        x0, y0 = int(np.floor(at[0] - mx + .001)), int(np.floor(at[1] - my + .001))
        for j, r in enumerate(rows):
            for i, c in enumerate(r):
                if c in legend:
                    self.put(x0 + i, y0 + j, legend[c], on)

    def find(self, part, **to):
        """The texel of a part where its builder's own measures (`FIELD`) come nearest `to`, each (value, units it is measured in), and how
        squarely the part faces the viewer there; None where that place is out of sight."""
        fr, best = self.frame, None
        for i, full in enumerate(fr.names):
            m = (fr.part == i) & fr.hit if full.split('#')[0] == part else None
            if m is not None and m.any():
                p = fr.point[m]
                d = np.sqrt(sum(exact.sq((FIELD[full][k](p) - v) * w) for k, (v, w) in to.items()))
                j = int(np.argmin(d))
                if d[j] < .5 and (best is None or d[j] < best[0]):
                    ys, xs = np.nonzero(m)
                    best = float(d[j]), (float(xs[j]), float(ys[j])), float(exact.by(fr.normal[ys[j], xs[j]], np.array(sdf.TOWARD)))
        return best and best[1:]

    def line(self, points, colour, on=None):
        """A line a texel wide through texels `points`."""
        for (x0, y0), (x1, y1) in zip(points, points[1:]):
            n = max(abs(x1 - x0), abs(y1 - y0), 1e-6)
            for t in np.linspace(0, 1, int(np.ceil(n)) + 1):
                self.put(np.floor(x0 + (x1 - x0) * t), np.floor(y0 + (y1 - y0) * t), colour, on)

    def only(self):
        self.img[~self.set] = 0
        self.nrm[~self.set] = 0
        self.glow[~self.set] = False


def paint_all(frame, base, on, over):
    """Every file's marks: called by `marks.paint` last."""
    shift = np.zeros(base.shape)
    here = set(base[frame.hit].tolist())
    for parts, fn in _PAINT:
        if here & parts:
            P = Paint(frame, base, on, shift, over)
            fn(P)
            shift = P.shift
            said = ~np.isnan(P.place)
            if said.any():
                names = np.array(list(frame.materials) + [''], dtype=object)[np.where(frame.part >= 0, frame.part, len(frame.materials))]
                shift = np.where(said, np.where(said, P.place, 0) + shift - ink.places(frame, names, look.MATERIALS), shift)
    return shift


def load():
    """Loads every model, once."""
    marks.MODELS = paint_all
    sys.path.insert(0, str(MODELS))                                         # before whatever folder a script was started from
    names = sorted(p.stem for p in MODELS.glob('*.py') if not p.stem.startswith('lib_'))
    for name in names:
        before = {n for n in names if n in sys.modules}
        _FILE[0] = name
        importlib.import_module(name)
        _FILE[0] = None
        early = {n for n in names if n in sys.modules} - before - {name}
        if name in before or early:                                          # it would be loaded under another's name, and before its turn
            raise ImportError(f'{name}: a model is loaded out of its turn: {sorted(early) or name}')
        for n, models in list(SOURCE.items()):
            if name in models:
                SOURCE[n] = tuple(dict.fromkeys(models + tuple(_LEANS.get(name, ()))))
