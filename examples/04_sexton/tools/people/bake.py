"""One picture of a person, drawn: the piece alone, with what hides it cut away,
lit as far as the game's own light leaves to it.

`listing.py` has which there are. `solid_of` builds a piece and what cuts it,
`render` traces and marks them, and `draw(job)` cuts the picture to what is
drawn of it; `store.py` keeps it. The models of `models/` are loaded at the end
of this file (`hook.py`).
"""
import math

import exact
import fast
import hook
import marks
from limbs import limb, mass
from pieces import *
from listing import *


def spot(b, point):
    """Where a point a thing hangs on is on the frame, px."""
    return screen(b.at('hips', (0.0, 0.0, 22.9)) if point == 'belt' else b.at('chest', NECK if point == 'neck' else SHOULDER[1 if point == 'rsh' else -1]))


def near(p):
    return p[0] + p[1]


def anchors(pose, facing):
    """A body frame's points, and which leg is the farther."""
    b = Bones(pose, facing)
    return {n: spot(b, n) for n in ('neck', 'belt', 'rsh', 'lsh')} | {'legs': 'rl' if near(b.at('foot1', ANKLE[1])) <= near(b.at('foot-1', ANKLE[-1])) else 'lr'}


def solid_of(piece, pose, facing, name='', hold=None, beat=0, cutters=True):
    """(solid, its layer, what cuts it)."""
    kind = kind_of(piece)
    if kind == 'limbs':
        return limb(piece, pose, facing, cutters)
    if kind == 'held':
        t = piece.removesuffix('_l')
        s = side_of(piece, name)
        h = Held(pose, facing, s)
        both_ = name in TWO or name == 'load'
        if t in LOADS or t in ('hammer', 'slung'):
            getattr(h, t)()
        else:
            more = dict(back=2.0) if t.removeprefix(XL) == 'gun' and name.startswith('L.rack') else {}
            h.in_hand(t, hold, s, beat, **more)
        for q in h.parts:
            q.layer = 'tool'
        if cutters:
            if t == 'claw':
                for a in (s,):
                    h.add('under', 'up', f'up{a}', sdf.cone(SHOULDER[a], ELBOW[a], 2.35, 1.85), 'cloth', (mix(SHOULDER[a], ELBOW[a], .5), 6))
            else:
                h.arms(SIDES if both_ else (s,))
            whole = '^' in name or BODY == 'giant'                             # nobody has it so but in plate: the body it is before or behind is that one
            h.parts += mass(Person(pose, facing), plate=whole, pads=False).parts
            if BODY == 'giant' and PADS:                                       # and the champion's shoulders, which are only theirs, cut what they are before
                h.parts += [setattr(q, 'layer', 'under') or q for q in Person(pose, facing).shoulders_only()]
        return h, 'tool', ('under',) if cutters else ()
    if piece in PADS:
        return Person(pose, facing).plate(), piece, ('plate', 'under') if cutters else ()
    if piece.startswith('st_'):
        s = Person(pose, facing)
        t, side = piece[3:].removesuffix('_l'), -1 if piece in SECOND_AT_HIP else 1
        if name == 'down':
            return s.on_ground(t), piece, ()
        if piece in ST_BELT:
            return s.under(8.0, arms=False).stowed(t, side), piece, ('under',)
        return s.core().stowed(t), piece, ('core',) if away(facing) else ()
    if piece == 'trunk' or piece in WEAR:
        s = Person(pose, facing)
        if piece in ('trunk', 'plate'):
            s.unworn = 1
            (s.trunk_ if piece == 'trunk' else s.plate)()
            return s, piece, ('under',) if any(q.layer == 'under' for q in s.parts) else ()      # a neck that is a piece of its own
        s.trunk_()
        if piece == 'apron':
            s.under(8.0, arms=False, top=22.5)
        getattr(s, piece)()
        return s, piece, ('trunk', 'under') if piece == 'apron' else ('trunk',)
    if piece.startswith('leg_'):
        s = Person(pose, facing).trunk_()
        getattr(s, piece[:-2])(1 if piece.endswith('_r') else -1)
        return s, 'limb', ('trunk',)
    if piece in CHEST or piece in BACK:
        s = Person(pose, facing).core()
        s.turn, s.beat = name, beat
        getattr(s, piece)()
        return s, piece, ('core',) if piece in CHEST or away(facing) else ()
    if piece in BELT:
        s = Person(pose, facing).under(8.0, arms=False)
        s.turn, s.beat = name, beat
        getattr(s, piece)()
        return s, piece, ('under',)
    if piece in NEAR_HEAD:                                                # a piece of a head: a face, its eyes, hair, a beard, a scar
        layer, cut_ = NEAR_HEAD[piece]
        s = Person(pose, facing) if piece == 'neck' or piece in NEEDS_CHEST else Head(pose, facing)
        getattr(s, piece)()
        if piece.startswith('face_') and name == 'bowed' and away(facing):              # its nape goes down into the clothes, and does not end over them like a chin
            s.parts += [setattr(q, 'layer', 'under') or q for q in Person(pose, facing).core().parts if 'neck' not in q.name]
            cut_ = ('under',)
        return behind_neck(s, piece, pose, facing), layer, cut_
    s = Head(pose, facing)
    layer = GRAFTS.get(piece) or FACES.get(piece) or HATS[piece]
    under = () if piece in FULL else ('under',)
    if under:
        s.bare()
    getattr(s, piece)()
    return behind_neck(s, piece, pose, facing), layer, under


BY_NECK = ('pot', 'pilgrim', 'wires', 'hair_pinned', 'hair_mohawk', 'hair_spikes')


def behind_neck(s, piece, pose, facing):
    """What the neck and the chest stand before: on someone's back a brim, a helmet and hair under a hat; the iron jaw always."""
    if piece == 'jaw' or abs(pose.lean) > 1 and (piece in BY_NECK or piece.startswith('under_')) and piece not in NEEDS_CHEST:
        s.parts += [setattr(q, 'layer', 'under') or q for q in Person(pose, facing).core().parts]
    return s


def away(facing):
    """The back is the nearer side."""
    r, f = trace.facing_axes(facing)
    return f[0] + f[1] < -.3


NO_FLOOR = {'habit_hood': 33.0, 'rig': 30.8}                          # where a model is cut off: a hood's at the neck, a mantle's at its hem


def cropped(fr, x0, y0, x1, y1):
    kw = {k: v for k, v in vars(fr).items()}
    for k, v in kw.items():
        if isinstance(v, np.ndarray) and v.shape[:2] == (fr.height, fr.width):
            kw[k] = v[y0:y1, x0:x1]
    kw['width'], kw['height'] = x1 - x0, y1 - y0
    return type(fr)(**kw)


def shown(solid, over, under, room):
    """How much of a layer the body leaves in sight, at a texel a px."""
    m = solid.model((over,) + tuple(under))
    mine = np.array([q.layer == over for q in solid.parts if q.layer == over or q.layer in under])
    fr = fast.hits(m, *room)
    all_ = fast.hits(solid.model((over,)), *room) >= 0
    return float(exact.total((fr >= 0) & mine[np.maximum(fr, 0)]) / max(exact.total(all_), 1))


OF_BODY, NEARER = ('u trunk', 'u skirt', 'u leg', 'u head', 'u neck'), 2.6          # never a shoulder's pad: that is over the arm on every body


def beside(b, piece, s):
    """How much nearer the viewer half an arm is than the middle of the body at its side, units."""
    p = b.at(f'up{s}', mix(SHOULDER[s], ELBOW[s], .6)) if piece.startswith('upr') else b.at(f'fore{s}', mix(ELBOW[s], WRIST[s], .7))
    return (near(p) - max(near(b.at('chest', (0.0, -.3, 27.0))), near(b.at('hips', (0.0, 0.0, 21.0))))) / math.sqrt(2)


QUIET = ('idle', 'walk', 'sit', 'kneel', 'crouch', 'sneak', 'lie')


def as_it_was(piece, name):
    """Whether an arm was drawn, and accepted, before `render` drew one that is sunk in a stout body whole: the lean man's sleeves, iron arm and mail
    always, and the champion's mail in what he does quietly and in all but two of the holds where a thing is low or on guard."""
    hold = name.strip('^-+~')
    return LEAN and piece.startswith(('mail', 'arm_iron', 'upr')) or BODY == 'giant' and piece.startswith('mail') and (
        name.rstrip('0123456789') in QUIET or hold.endswith(('.low', '.guard')) and hold not in ('S.guard', 'X.low'))


def room_of(kind, piece, name):
    """What a picture is drawn in: a body's frame, and more round it for what is held or put away, and for the arms of someone who falls. The champion's
    fit in his own, whose texels are not the other's."""
    return ROOMY if kind == 'held' or piece.startswith('st_') or kind == 'limbs' and name.startswith('fall') and BODY != 'giant' else (SIZE, ANCHOR)


def render(piece, name, k, facing):
    """(picture, normals, what glows, where its corner is in a body's frame, flags)."""
    pose, point, hold = pose_of(piece, name, k)
    kind = kind_of(piece)
    s, over, under = solid_of(piece, pose, facing, name, hold, k)
    s.room = room_of(kind, piece, name)
    flags = dict(front=1, high=0, deep=0.0)
    if kind in ('limbs', 'held') and under:
        side = side_of(piece, name)
        b = s.b
        flags['deep'] = near(b.at(f'fore{side}', b.fist(side)))
        if piece.startswith('upr'):
            flags['high'] = int(near(b.at(f'up{side}', ELBOW[side])) - near(b.at('chest', SHOULDER[side])) > 2.4)
        its = [q for q in s.parts if q.layer in under and q.name.startswith('sc_')] if kind == 'limbs' else []        # what lets a hand out does not hide it
        for q in its:
            q.layer = 'its sleeve'
        seen = shown(s, over, under, s.room)
        for q in its:
            q.layer = under[0]
        if kind == 'limbs' and seen < .97 and beside(b, piece, side) > NEARER and not as_it_was(piece, name):      # on the near side, sunk in a stout body: before it, whole
            s.parts = [q for q in s.parts if q.layer == over or not q.name.startswith(OF_BODY)]
        elif seen < .5 and piece != 'slung' and (kind != 'held' or (near(b.at(f'fore{side}', b.fist(side))) - max(near(b.at('chest', (0.0, -.3, 27.0))), near(b.at('hips', (0.0, 0.0, 21.0))))) / math.sqrt(2) <= NEARER):      # mostly hidden: whole, and behind them; but what a fist before the chest holds is only hidden by the fist
            flags['front'], flags['high'] = 0, 0
            s, over, under = solid_of(piece, pose, facing, name, hold, k, cutters=False)
            s.room = room_of(kind, piece, name)
    if kind == 'pads' and shown(s, over, under, s.room) < .5:                       # the farther one, mostly behind the chest and the neck: whole, and drawn before them
        flags['front'] = 0
        s, over, under = solid_of(piece, pose, facing, name, hold, k, cutters=False)
        s.room = SIZE, ANCHOR
    (W, H), anchor = s.room
    W, H = round(W * TEX), round(H * TEX)
    m = s.model((over,) + tuple(under))
    fr = fast.trace(m, *s.room, texels=TEX, inside=s.window((over,)), steps=90 if LEAN and piece not in hook.MODELLED else 170)
    fr.piece, fr.turn, fr.view, fr.bones = piece, name, facing, s.b                 # for a file's own marks
    fr.emblems = {q.name: q.emblem for q in s.parts if q.emblem and q.name in fr.names}
    if name == 'lying' and piece in NO_FLOOR:                        # lying down shows a hood from below: it is open there, and the chest is seen
        gone = fr.hit & (fr.rest[..., 2] < NO_FLOOR[piece] + .3) & ((exact.by(fr.normal, np.array(s.b.seg['head'].m)))[..., 2] < -.5)
        fr.hit, fr.part = fr.hit & ~gone, np.where(gone, -1, fr.part)
    layers = [q.layer for q in s.parts if q.layer == over or q.layer in under]
    img, nrm, glow = np.zeros((H, W, 4), np.uint8), np.zeros((H, W, 4), np.uint8), np.zeros((H, W), bool)
    corner = round((ANCHOR[0] - anchor[0]) * TEX), round((ANCHOR[1] - anchor[1]) * TEX)
    ys, xs = np.nonzero(fr.hit)
    if len(xs):
        x0, y0, x1, y1 = max(int(xs.min()) - 4, 0), max(int(ys.min()) - 4, 0), min(int(xs.max()) + 5, W), min(int(ys.max()) + 5, H)
        a, b, c = marks.picture(cropped(fr, x0, y0, x1, y1), layers, (over,), jump=.5)       # the wear is painted on what is there alone
        if piece in hook._LAST:
            e = hook.End(piece, name, facing, s, cropped(fr, x0, y0, x1, y1), a, b, c, x0, y0)
            hook._LAST[piece](e)
            a, b, c = e.img, e.nrm, e.glow
        img[y0:y1, x0:x1], nrm[y0:y1, x0:x1], glow[y0:y1, x0:x1] = a, b, c
    return img, nrm, glow, corner, flags, spot(s.b, point) if point else (0, 0)


def crumb(piece, name):
    """The largest speck of a picture that is dropped, texels: a corner of a hem or a cuff seen past a limb, with nothing round it. What the lean man
    wears with no model of its own keeps its specks but low down, and brows, eyes, ink and what is held keep theirs always."""
    if BODY == 'giant' and kind_of(piece) == 'held':              # his weapons are drawn anew at his size
        return 4
    if piece in EYED or piece in HAIRY and not piece.startswith('beard') or piece in INKED or kind_of(piece) == 'held' or piece.startswith('st_'):
        return 0
    if not (piece in hook.MODELLED or BODY != 'man_lean' or name.rstrip('0123456789') in LOW or name == 'lying'):
        return 0
    return 8 if kind_of(piece) != 'body' else 26 if piece == 'apron' else 13        # an apron's hem shows past a leg by its ink alone


def draw(job):
    """The picture, cut to what is drawn of it: `img` its colours without light and `nrm` its normals as bytes, `glow` what no light and
    no tint reaches, `box` where it stands in a body's frame, texels, `at` the point it hangs from there, px, and `flags`: whether it is
    before the body, whether over what is on the chest, and how near it is."""
    img, nrm, glow, (cx, cy), flags, at = render(*job)
    if crumb(job[0], job[1]):
        off = marks.swept_clean(img, crumb(job[0], job[1]))
        img[off], nrm[off], glow[off] = 0, 0, False
    if job[0] in FROM_BEFORE and away(job[3]):
        img[:], nrm[:], glow[:] = 0, 0, False
    ys, xs = np.nonzero(img[..., 3])
    x0, y0, x1, y1 = (int(xs.min()), int(ys.min()), int(xs.max()) + 1, int(ys.max()) + 1) if len(xs) else (0, 0, 1, 1)
    if len(xs) and (x0 == 0 or y0 == 0 or x1 == img.shape[1] or y1 == img.shape[0]):
        raise ValueError(f'{job}: at the edge of its frame')
    return dict(img=img[y0:y1, x0:x1], nrm=nrm[y0:y1, x0:x1], glow=glow[y0:y1, x0:x1], box=np.array((x0 + cx, y0 + cy, x1 + cx, y1 + cy)),
                at=np.array(at), flags=np.array((flags['front'], flags['high'], flags['deep'])))


hook.load()
