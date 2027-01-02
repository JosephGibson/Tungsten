"""The painter's people as the game has them: what each of them wears by the kit's
`pieces` (`crates/tungsten-kit/src/present/pieces.rs`), and how their arms are held.

`compose.order_of` puts somebody together by rules; the kit knows pieces, points
on a body's frame, a limb's poses and tags. This is what stands between them:

- `entries()`, every `pieces` entry. Its ID is the painter's name of a piece, and
  a piece that hangs in more ways than one has an entry for each: an arm with the
  hand open hangs from its own shoulder, `_shut` on something from the one all
  bodies share, `_both` hands on one thing from the neck.
- `spots()`, the points of a frame: which picture of what hangs there, and where.
- the rows of every limb's poses, made from `compose.hands_of`: it is asked for
  every pair of things two hands may have, in every clip, frame and state, and the
  rows are the fewest this finds that give back each answer. The neck, which
  everyone wears, has the empty arms'; each thing has its own; the left's go last.
- `person()`, what somebody is told to wear, with their tags, clip and dyes.
- `kit()`, the kit's own rules once more, to hold all that to `order_of`.

    python3 -B tools/people/dress.py [people=2000] [bodies=man_lean]
"""
import functools
import itertools
import json
import math
import sys

import numpy as np

from bake import *
import compose                                                             # after `bake`, whose own `compose` turns bones
import names
import store
from compose import LOOK, METALS, SECOND, UNDYED, WORN, belt_turn, chest_facing, lamp_down, lies, turned
from sheets import anchor, texels

RIGHT = tuple(t for t in KIND if KIND[t] not in 'BQT')                      # once more, for what a model has added
NOBODYS = ('sack',)                                                        # over the shoulder a sack is `slung`, and that is all anybody does with one
BEHIND_PACK = {'gun': 'longgun', 'saw': 'sawsword'}                         # the points of what stands farther out on a Warden's back, each with one of the things it is for
# ---- tags: what whoever dresses someone says of their arms. A weapon in the hand and low has none
READY, AWAY, RIGHT_AWAY = 'arms.ready', 'arms.away', 'arms.right_away'      # held ready; what the hands had is put away; what the right had is, and the left has its own still
PAIR, WALL_ = 'arms.pair', 'arms.shield'                                    # the left hand has something of its own; that is a shield
PLATED, GREAT = 'arms.plate', 'arms.champion'                               # a Warden's arms, which stand clear of the shoulders; and the champion's too, in whose hands a thing of ordinary size is small
TAGS = (READY, AWAY, RIGHT_AWAY, PAIR, WALL_, PLATED, GREAT)
PUT_BY_RIGHT, PUT_BY_LEFT = {'any': [AWAY, RIGHT_AWAY]}, {'none': [PAIR, WALL_]}
# ---- clips
SAID = {'P': 'pistol', 'P2': 'slug', 'L': 'rifle', 'L2': 'gun', 'H': 'arc', 'S': 'blade', 'D': 'duel', 'K': 'knife', 'M': 'maul', 'X': 'pole', 'C': 'claw', 'W': 'mace', 'T': 'hammer'}
SQUARE = 'pistols'                                                         # a pistol beside something else: not side-on
WEST = '_west'


def stance(name):
    return 'fight', FIGHT.index(name)


@functools.cache
def clips():
    """{a clip of the game: ([(the painter's clip, the frame of it) at each of its frames], [how long each shows, ms], whether it goes round)}. What a shield-bearer
    shows where they are turned over has a clip of its own: there the fight's frames are others, and so is every hold."""
    out = {}
    for m in [c for c in (*CLIPS, *DOES) if c != 'fight']:
        out[m] = (shows(m), *lasts(m))
    out['carry'] = out['walk']
    for g in ('ready', 'garde'):
        out[g] = [stance(g), stance(g + '+')], [520, 520], True
    for row, acts in ACTS.items():
        for act, steps in acts.items():
            if act in ('held', 'ready'):
                continue
            name = 'strike' if act == 'strike' else f'{SAID[row]}_{act}'
            out[name] = [stance(s[0]) for s in steps], [s[3] for s in steps], False
            if row == 'P':
                out[f'{SQUARE}_{act}'] = [stance('ready') for _ in steps], [s[3] for s in steps], False
    for name, (frames, ms, round_) in list(out.items()):
        over = [(c, FIGHT.index(FIGHT[k] + '~')) if c == 'fight' and FIGHT[k] + '~' in FIGHT else None if c == 'fight' else (c, k) for c, k in frames]
        if None not in over and not name.startswith(tuple(SAID[r] + '_' for r in SAID if r not in SHIELDED)) and name not in NO_SHIELD:
            out[name + WEST] = over, ms, round_
    return out


NO_SHIELD = ('work', 'shovel', 'haul', 'carry', 'throw', 'stoop', 'eat', 'sit', 'kneel', 'lie', 'fall')      # where the shield is put away: nobody is another way about


def clip_of(look, tool=None, off=None, state='held', move='stand', act=None, step=0, k=0, west=False, **_):
    """(the clip, which frame of it) of someone in the painter's words."""
    shown, _, _, hands, _, _ = compose.hands_of(look, tool=tool, off=off, state=state, move=move, act=act, step=step, k=k, west=west)
    row, wall = compose.act_of('slung' if tool == 'sack' else tool, off)
    turned_ = any(h.endswith('~') for _, h in hands)
    if move != 'stand':
        name = move
    elif shown[0] != 'fight':
        name = 'idle'
    elif act and act in ACTS.get(row, ()) and state != 'away':
        name, k = 'strike' if act == 'strike' else f'{SQUARE if row == "P" and off and KIND[off] in "PQN" else SAID[row]}_{act}', step
    else:
        name, k = FIGHT[shown[1]].rstrip('~').rstrip('+'), k % 2
    name += WEST if turned_ else ''
    assert clips()[name][0][k] == shown, (name, k, clips()[name][0], shown)
    return name, k


# ---- the points of a frame
@functools.cache
def spots(body, clip, k, facing):
    """{the name of a point: where it is, px} on a frame of a body. What follows the first word is which picture of a piece shows there."""
    its, (nod, bend, hips), f2 = store.points(body)[f'{clip}_{k}_{facing}'], turned(clip, k), chest_facing(clip, k, facing)
    own = '' if body in ('man_lean', 'giant') else 'l'                       # where the lean man's shoulders would be on this body: what all share hangs from there
    neck, belt = tuple(its['neck']), tuple(its['belt'])
    out = {f'neck_{facing}_{bend}': neck, f'head_{facing}_{nod}': neck, f'chest_{f2}_{bend}': neck, f'belt_{facing}_{hips}': belt,
           f'low_{facing}_{belt_turn(LOW_BELT[0], clip, k)}': belt, f'stow_{facing}_{belt_turn("st_", clip, k)}': belt,
           f'lamp_{facing}_down' if lamp_down(clip, k) else f'lamp_{facing}_level': tuple(ANCHOR) if lamp_down(clip, k) else belt}
    for s in 'rl':
        out[f'pad_{s}_{facing}_{names.word(FIGHT[k] if clip == "fight" else bend)}'] = tuple(its[s + 'sh'])
        out[f'shoulder_{s}'], out[f'hand_{s}'] = tuple(its[s + 'sh']), tuple(its[own + s + 'sh'])
    if not lies(clip, k):                                                  # nobody lies on what is on their back
        for point, thing, plate in (('back', None, False), ('halberd', 'halberd', False), ('crozier', 'crozier', False), *((p, like, True) for p, like in BEHIND_PACK.items())):
            step = compose.stepped('st_' + thing, bend, plate, clip, k, f2) if thing else None
            out[f'{point}_{f2}_{bend}'] = tuple(a + b for a, b in zip(neck, step)) if step else neck
    return out


# ---- what there is to wear
def dye_of(piece):
    """Which of its wearer's dyes tints a piece: `compose.dye_for`, told by the piece alone."""
    if piece in SKIN or piece.startswith(('arm_flesh', 'hand_flesh')):
        return 'skin'
    if piece in HAIRY:
        return 'hair'
    if piece in INKED:
        return 'ink' if piece.startswith('ink_') else 'scar'
    if piece.startswith('leg_boot'):
        return 'boots'
    if piece.startswith('cuff_trim'):
        return 'metal'
    if piece.startswith(('upr', 'cuff')):
        return 'sleeve'
    if piece in UNDYED or piece in EYED:
        return None
    return 'cloth' if piece in WEAR and piece != 'apron' else 'second' if piece in SECOND else 'metal' if piece in METALS else None


ONE_OF = {'skin': ('neck',), 'hair': ('hair_bald',), 'scar': ('scar_cut',), 'ink': ('ink_sign',), 'boots': ('leg_boot_r',), 'metal': ('eye',), 'sleeve': ('upr_rolled_r',), 'cloth': ('smock', 'overall', 'coat'), 'second': ('hood',)}


def dyes(look):
    """{a dye's name: its numbers} of someone, for what they wear; what has none is as it is drawn."""
    out = {}
    for name, pieces in ONE_OF.items():
        worn = [p for p in pieces if p in look['wear']] or pieces[:1]
        dye = compose.dye_for(worn[0], look)
        if dye is not None:
            out[name] = dye
    return out


def rgba(dye):
    """A dye as the game keeps a colour: 256 steps of each."""
    return [*(min(max(round(v * 255), 0), 255) for v in dye), 255]


def sided(piece):
    return piece[-1] if piece[-2:] in ('_r', '_l') else 'r'


def points_of(piece, name):
    """What an arm or a thing in a hand hangs from in a hold: `neck`, or a shoulder."""
    return pose_of(piece, name, 0)[1]


def holds_both(tool):
    """Whether a thing is ever in both hands."""
    return tool in HELD and any(points_of(tool, n) == 'neck' for n in HELD[tool])


def _sprite(piece):
    return names.sprite(piece, 'any')


def arm_entries(piece):
    """{entry: what it is} of one part of an arm."""
    d, own = piece[-1], piece.startswith('upr_')
    base = {'sprite': _sprite(piece), **({'dye': dye_of(piece)} if dye_of(piece) else {})}
    side = {'r': 'right', 'l': 'left'}[d]
    shut = f'shoulder_{d}' if own else f'hand_{d}'
    return {piece: {**base, 'at': f'shoulder_{d}', 'limb': side}, f'{piece}_shut': {**base, 'at': shut, 'limb': f'{side}_shut'}, f'{piece}_both': {**base, 'at': 'neck', 'limb': f'{side}_both'},
            f'{piece}_shut_west': {**base, 'at': shut, 'limb': f'{side}_shut_west'}, **({f'{piece}_west': {**base, 'at': f'shoulder_{d}', 'limb': f'{side}_west'}} if d == 'l' else {})}


def held_entries(piece):
    """{entry: what it is} of a thing in a hand."""
    d = 'l' if piece.endswith(('_l', 'shield')) else 'r'
    side, other = ({'r': 'right', 'l': 'left'}[x] for x in (d, 'rl'[d == 'r']))
    plain = piece.removesuffix('_l')
    turn = names.turns_of(piece)
    base = {'sprite': _sprite(piece), **({'loop': {'frames': len(turn), 'seconds': names.LOOSE}} if turn else {})}
    out = {piece: {**base, 'at': f'hand_{d}', 'limb': f'{side}_thing'}}
    if KIND[plain] == WORN:                                                # a claw goes where an open hand is, too
        out[f'{piece}_open'] = {**base, 'at': f'shoulder_{d}', 'limb': f'{side}_thing_open'}
    if d == 'r' and holds_both(piece):
        out[f'{piece}_both'] = {**base, 'at': 'neck', 'limb': 'right_thing_both'}
    if piece.endswith('shield') or d == 'r' and KIND[piece] in SHIELDED:    # and where its bearer is turned over it is in the other
        out[f'{piece}_west'] = {**base, 'at': f'hand_{"rl"[d == "r"]}', 'limb': f'{other}_thing_west'}
    return out


def stowed_entries(piece):
    """{entry: what it is} of a thing put away. One that either hand may have had has an entry for each, since which is away is told apart."""
    thing = piece.removeprefix('st_')
    plain = thing.removesuffix('_l')
    base = {'sprite': _sprite(piece)}
    at = 'lamp' if piece in DOWN else 'stow' if piece in BELT else {'halberd': 'halberd', 'crozier': 'crozier'}.get(plain.removeprefix(XL), 'back')
    out = {}
    lefts, rights = plain in LEFT and (thing.endswith('_l') or plain not in PISTOLS), not thing.endswith('_l') and plain in RIGHT
    for name, on, when in ((piece, rights, PUT_BY_RIGHT), (piece if not rights else piece + '_l', lefts, PUT_BY_LEFT)):
        if not on:
            continue
        far = compose.STEPS['plate'].get(plain.removeprefix(XL)) if at == 'back' else None
        if far:                                                            # behind a Warden's pack, and not in it
            step = next(p for p, like in BEHIND_PACK.items() if compose.STEPS['plate'][like] == far)
            out[name], out[name + '_plate'] = {**base, 'at': at, 'when': {**when, 'none': [*when.get('none', ()), PLATED]}}, {**base, 'at': step, 'when': {'all': [PLATED], **when}}
        else:
            out[name] = {**base, 'at': at, 'when': when}
    return out


def entries_of(piece):
    """{the ID of a `pieces` entry: what it is} of a piece of the painter's, its poses left out. It has no place of its own: every picture has one."""
    kind, dye = kind_of(piece), dye_of(piece)
    base = {'sprite': _sprite(piece), **({'dye': dye} if dye else {})}
    if piece == 'trunk' or piece in NOBODYS:                               # the body itself
        return {}
    if kind == 'body':
        return {piece: {**base, **({'parts': ['body']} if piece == 'plate' else {})}}      # a Warden's shell has the body in it, and the legs
    if kind == 'limbs':
        return arm_entries(piece)
    if kind == 'held':
        return held_entries(piece)
    if kind == 'pads':
        return {piece: {**base, 'at': f'pad_{piece[-1]}'}}
    if piece.startswith('st_'):
        return stowed_entries(piece)
    if piece == 'neck':
        return {piece: {**base, 'at': 'neck'}}
    if piece == 'sling':                                                   # by it hangs what either hand put away on the back: one of the two is drawn
        return {piece: {**base, 'at': 'chest', 'when': PUT_BY_RIGHT, 'parts': [piece]}, piece + '_l': {**base, 'at': 'chest', 'when': PUT_BY_LEFT, 'parts': [piece]}}
    turn = names.turns_of(piece)
    at = 'chest' if piece in CHEST else 'back' if piece in BACK else ('low' if piece in LOW_BELT else 'belt') if piece in BELT else 'head'
    return {piece: {**base, 'at': at, **({'loop': {'frames': len(turn), 'seconds': names.SECONDS[piece]}} if turn else {})}}


@functools.cache
def entries():
    """Every `pieces` entry."""
    return {i: its for piece in dict.fromkeys((*WEAR, *('leg_' + l for l in LEGS), 'neck', *HUNG, *PADS, *LIMBS, *HELD)) for i, its in entries_of(piece).items()}


# ---- how the arms are held
LIMBS_OF = {'r': ('right', 'right_shut', 'right_both', 'right_thing', 'right_thing_open', 'right_thing_both', 'left_shut_west', 'left_west', 'left_thing_west'),
            'l': ('left', 'left_shut', 'left_both', 'left_thing', 'left_thing_open', 'right_shut_west', 'right_thing_west')}      # of whose arm each is the picture


def limbs_of(R, L, hands):
    """{a limb: its pose} of two arms and what is in them, as `hands_of` has them."""
    west = WEST if any(h.endswith('~') for _, h in hands) else ''
    out = {}
    for side, d, pose in (('right', 'r', R), ('left', 'l', L)):
        on = points_of(f'arm_flesh_{d}', pose)
        out[side + ('_both' if on == 'neck' else '' if empty(pose) else '_shut') + west] = pose
    for t, hold in hands:
        side = {1: 'right', -1: 'left'}[side_of(t, hold)]
        out[f'{side}_thing' + ('_both' if points_of(t, hold) == 'neck' else '_open' if empty(hold) else '') + west] = hold
    return out


def tags_of(look, tool=None, off=None, state='held', move='stand', hands=(), **_):
    """What their tags say of their arms."""
    right, left = any(t == ('slung' if tool == 'sack' else tool) for t, _ in hands), any(t in (off, f'{off}_l') and t.endswith(('_l', 'shield')) for t, _ in hands)
    out = {READY} if compose.settled(move, state) == 'ready' else set()
    if tool and not right:
        out.add(RIGHT_AWAY if left else AWAY)
    if left:
        out.add(WALL_ if KIND[off] == 'Q' else PAIR)
    return frozenset(out | ({PLATED} if 'plate' in look['wear'] else set()) | ({GREAT} if look['body'] == 'giant' else set()))


CLASSES = ({'body': 'man_lean', 'wear': ('smock',)}, {'body': 'man_lean', 'wear': ('plate',)}, {'body': 'giant', 'wear': ('plate',)})      # all that the holds know of a wearer


def words_of(look, tool, off):
    """Everything someone with these two things may be told to do, in the painter's words."""
    plate, (acts, wall) = 'plate' in look['wear'], compose.acts_of('slung' if tool == 'sack' else tool, off)
    sides = (False, True) if wall else (False,)
    for state in ('held', 'ready', 'away'):
        for move in ['stand', *(m for m in (*CLIPS, *DOES) if m not in ('fight', 'idle'))]:
            if not (plate and move in NO_WARDENS):
                for k in range(len(shows('idle' if move == 'stand' else move))):
                    yield from (dict(tool=tool, off=off, state=state, move=move, k=k, west=w) for w in sides)
    for act, steps in acts.items():
        if act not in ('held', 'ready'):
            yield from (dict(tool=tool, off=off, state='ready', act=act, step=n, west=w) for n in range(len(steps)) for w in sides)


def things(look, left):
    """What someone may have in a hand, and nothing."""
    plate = 'plate' in look['wear']
    fits = lambda t: (t not in MADE_FOR if look['body'] == 'giant' else not t.startswith(XL)) and not (plate and KIND[t] in 'BTVY')
    return [None, *(t for t in dict.fromkeys(LEFT if left else (*RIGHT, 'hammer', 'crate', 'sack', 'cell')) if t != 'slung' and fits(t))]


@functools.cache
def asked():
    """{(the right's thing, the left's, clip, tags): [the limbs at each frame]}: all that anybody does."""
    out = {}
    for look in CLASSES:
        for tool, off in itertools.product(things(look, False), things(look, True)):
            for w in words_of(look, tool, off):
                _, R, L, hands, _, _ = compose.hands_of(look, **w)
                clip, n = clip_of(look, **w)
                key = tool, off, clip, tags_of(look, **w, hands=hands)
                frames = out.setdefault(key, [None] * len(clips()[clip][0]))
                limbs = limbs_of(R, L, hands)
                assert frames[n] in (None, limbs), ('two holds in one case', key, n, frames[n], limbs)
                frames[n] = limbs
                if clip == 'walk':
                    out.setdefault((tool, off, 'carry', key[3]), [None] * len(frames))[n] = limbs
    return out


NONE, OTHERS = (), None                                                    # a limb that is not seen; one that is not this piece's to say


def _case(frames, limb):
    """A limb's poses over a clip's frames."""
    poses = tuple(f.get(limb) for f in frames)
    if not any(poses):
        return NONE
    assert all(poses), (limb, poses)
    return poses if len(set(poses)) > 1 else poses[:1]


def _fits(row, clip, tags):
    c, all_, none = row
    return c in (None, clip) and all_ <= tags and not none & tags


def _rows(cases):
    """Few rows by which a limb has what each case says, the first that fits: [((clip or None, the tags asked for, those barred), its poses)]. A case is (clip, tags,
    poses, what it is): `must` be said, `may` be, since an earlier piece says so, or `any` thing may be said. Each row starts as all that one case is, and loses
    what it can without reaching a case that says something else; the one that says most of what is left goes in."""
    cases = list(dict.fromkeys(cases))
    bits = lambda on: sum(1 << n for n, c in enumerate(cases) if on(c))
    clip_, tag = {c: bits(lambda x, c=c: x[0] == c) for c in dict.fromkeys(c[0] for c in cases)}, {t: bits(lambda x, t=t: t in x[1]) for t in TAGS}
    said, must, open_, out = bits(lambda c: c[3] != 'any'), bits(lambda c: c[3] == 'must'), (1 << len(cases)) - 1, []
    of = {v: bits(lambda c, v=v: c[2] == v) for v in dict.fromkeys(c[2] for c in cases)}

    def reach(clip, all_, none):
        on = open_ if clip is None else open_ & clip_[clip]
        for t in all_:
            on &= tag[t]
        for t in none:
            on &= ~tag[t]
        return on
    while open_ & must:
        best, seen = None, set()
        for n, (clip, tags, poses, what) in enumerate(cases):
            if what != 'must' or not open_ >> n & 1:
                continue
            bad = said & ~of[poses]
            row = clip, tags, frozenset(TAGS) - tags
            while row not in seen:
                seen.add(row)
                less = [(None, *row[1:])] * (row[0] is not None) + [(row[0], row[1] - {t}, row[2]) for t in sorted(row[1])] + [(row[0], row[1], row[2] - {t}) for t in sorted(row[2])]
                good = [(on.bit_count(), -i, r) for i, r in enumerate(less) for on in [reach(*r)] if not on & bad]
                if not good:
                    break
                row = max(good)[2]
            else:
                continue
            many = ((reach(*row) & must).bit_count(), row[0] is None, -len(row[1]) - len(row[2]))
            if best is None or many > best[0]:
                best = many, row, poses
        out.append(best[1:])
        open_ &= ~reach(*best[1])
    return out


def _joined(of_limbs):
    """The rows of several limbs as rows of a piece: what has one filter is one row, and each limb's stay in their order."""
    left, out = {l: list(rows) for l, rows in of_limbs.items() if rows}, []
    while left:
        heads = {}
        for l, rows in left.items():
            heads.setdefault(rows[0][0], []).append(l)
        later = lambda row: any(row == r for l, rows in left.items() for r, _ in rows[1:])
        row = max(heads, key=lambda r: (not later(r), len(heads[r])))
        out.append((row, {l: left[l].pop(0)[1] for l in heads[row]}))
        left = {l: rows for l, rows in left.items() if rows}
    return out


def _said(row, show):
    """A row as the game's data has it."""
    clip, all_, none = row
    when = {k: sorted(v) for k, v in (('all', all_), ('none', none)) if v}
    return {**({'clip': clip} if clip else {}), **({'when': when} if when else {}), 'show': {l: names.word(p[0]) if len(p) == 1 else [names.word(x) for x in p] for l, p in show.items()}}


@functools.cache
def held_rows():
    """{an entry: its rows, before they are written as data}: the neck's are the empty arms', and every thing has its own."""
    all_, out = asked(), {}
    frames_of = lambda tool, off: [(clip, tags, frames) for (t, o, clip, tags), frames in all_.items() if t == tool and o == off]
    empty_ = frames_of(None, None)
    base = {l: _rows([(c, t, _case(f, l), 'must' if _case(f, l) else 'may') for c, t, f in empty_]) for l in ('right', 'right_shut', 'left', 'left_shut')}
    # a shield-bearer's empty right hand is drawn on the left where they are turned over
    turned_ = [(clip, tags, f) for (t, o, clip, tags), f in all_.items() if t is None and o is not None and KIND[o] == 'Q' and WALL_ in tags]
    for l in ('left_west', 'left_shut_west'):
        base[l] = _rows([(c, t, _case(f, l), 'must' if _case(f, l) else 'may') for c, t, f in turned_])
    out['neck'] = base
    basis = lambda l, clip, tags: next((v for row, v in base.get(l, ()) if _fits(row, clip, tags)), NONE)

    def cases(limb, its):
        """A limb's cases for a piece: what it has to say over the neck's."""
        rows = []
        for clip, tags, frames, mine in its:
            v = _case(frames, limb)
            rows.append((clip, tags, v, 'any' if not mine else 'may' if v == basis(limb, clip, tags) else 'must'))
        return rows if any(r[3] == 'must' for r in rows) else []
    for tool in dict.fromkeys(t for t, *_ in all_ if t):
        its = [(clip, tags, f) for (t, off, clip, tags), f in all_.items() if t == tool and (clip != 'shovel' or tool == 'shovel')]

        def mine(l, clip, tags):
            """Whether a limb is this thing's to say: not what the left hand's own thing does, nor what a shield says of someone turned over."""
            return not (l in LIMBS_OF['l'] and l != 'left_both' and {PAIR, WALL_} & tags or clip.endswith(WEST) and not l.endswith(WEST))
        of = {l: cases(l, [(c, t, f, mine(l, c, t)) for c, t, f in its]) for l in (*LIMBS_OF['r'], 'left', 'left_shut', 'left_both')}
        out['slung' if tool == 'sack' else tool] = {l: _rows(c) for l, c in of.items() if c}
    for off in dict.fromkeys(o for _, o, *_ in all_ if o):
        its = [(clip, tags, f, bool({PAIR, WALL_} & tags)) for (t, o, clip, tags), f in all_.items() if o == off]
        of = {}
        for l in LIMBS_OF['l']:                                             # of the arm itself it says all while that hand has it: what the other hand's thing says of it is not so
            of[l] = _rows([(c, t, _case(f, l) if on else OTHERS, 'must' if on and (_case(f, l) or l in ('left', 'left_shut')) else 'may') for c, t, f, on in its])
        if KIND[off] == 'Q':
            for l in ('right', 'right_shut', 'right_thing', 'right_thing_open'):      # and turned over, that the other arm is drawn as the left one
                of[l] = _rows([(c, t, NONE if c.endswith(WEST) else OTHERS, 'must' if c.endswith(WEST) else 'may') for c, t, _, _ in its])
        of = {l: rows for l, rows in of.items() if rows}
        out[off if off.endswith('shield') else off + '_l'] = of
    return out


@functools.cache
def rows():
    """{an entry: its `poses`} as the game's data has them."""
    return {piece: [_said(row, show) for row, show in _joined(of)] for piece, of in held_rows().items()}


# ---- somebody
def _arms(look):
    """The pieces of the two arms someone has, the right's and the left's, each as it is drawn on either side: {side: [pieces]}."""
    if 'plate' in look['wear']:
        return {d: {s: [f'mail_{s}'] for s in 'rl'} for d in 'rl'}
    long_ = any(compose.SLEEVE.get(x) == 'coat' for x in look['wear'])
    parts = lambda a, s: [f'upr_coat_{s}', f'hand_{a}_{s}', f'cuff_coat_{s}', f'cuff_trim_{s}'] if long_ else [f'upr_rolled_{s}', f'arm_{a}_{s}']
    return {d: {s: parts(a, s) for s in 'rl'} for d, a in zip('rl', look['arms'])}


def put_away(t, left):
    """The entry of a thing that a hand has put away, if it is seen at all."""
    p = f'st_{t}' + ('_l' if left and t in PISTOLS else '')
    return p + ('_l' if left and p in entries() and not p.endswith('_l') and t in RIGHT else '') if p.removesuffix('_l')[3:] in STOW else None


def wears(look, tool=None, off=None, move='stand', **_):
    """The entries somebody wears, in the order they put them on. Whatever they have in hand or put away is all of it there: tags and poses tell which is seen."""
    look, plate = {**LOOK, **look}, 'plate' in look.get('wear', LOOK['wear'])
    tool = 'slung' if tool == 'sack' else tool
    has = ['shovel'] if move == 'shovel' else [tool] if tool else []          # nobody digs without one, and what else they had is put away
    wall = compose.act_of(tool, off)[1]
    away = [p for p in (put_away(tool, False) if tool else None, put_away(off, True) if off and (off != tool or off in PISTOLS) else None) if p]
    far = lambda p: [q for q in (p, f'{p}_plate') if q in entries()]
    on_back = lambda p: p.removesuffix('_l') in ST_BACK or p in ST_BACK
    first, mid, last = compose.chest_of(look)
    arms = _arms(look)
    out = ['neck'] + ([] if plate else [f'leg_{l}_{d}' for l, d in zip(look['legs'], 'rl')]) + list(look['wear']) + [b for b in look['belt']]
    out += [q for p in away for q in far(p)] + (PADS if plate else []) + [*first, *mid, *last]
    out += [] if plate else ['sling' + '_l' * left for left, p in ((False, put_away(tool, False) if tool else None), (True, put_away(off, True) if off else None)) if p and on_back(p)]
    out += list(look['back'])
    for d, side in (('r', 'right'), ('l', 'left')):
        for p in arms[d][d]:
            out += [p, f'{p}_shut'] + ([f'{p}_both'] if any(holds_both(t) for t in has) else [])
        if wall:                                                          # turned over, each arm is drawn as the other
            other = 'lr'[d == 'l']
            out += [q for p in arms[d][other] for q in (f'{p}_west', f'{p}_shut_west') if q in entries()]
    out += compose.head_of(look)
    if look['hat'] not in FULL:
        out += [*look['grafts'], *([look['mask']] if look['mask'] else [])]
    out += [look['hat'], *compose.over_roll(look)] if look['hat'] else []
    for t in has:
        out += [q for q in (f'{t}_west', f'{t}_both', f'{t}_open', t) if q in entries()]
    if off:
        o = off if off.endswith('shield') else f'{off}_l'
        out += [q for q in (f'{o}_west', f'{o}_open', o) if q in entries()]
    return [p for p in out if p in entries()]


def person(look, facing, **w):
    """Somebody in the painter's words as the game is told of them."""
    look = {**LOOK, **look}
    _, _, _, hands, _, _ = compose.hands_of(look, **{k: v for k, v in w.items() if k != 'beat'})
    clip, n = clip_of(look, **w)
    return dict(body=look['body'], clip=clip, facing=facing, frame=n, wear=wears(look, **w), tags=sorted(tags_of(look, hands=hands, **w)), dyes={k: rgba(v) for k, v in dyes(look).items()})


# ---- the kit's rules
F4 = np.dtype('f4')                                                        # its numbers are of four bytes, and where a picture goes hangs on that


def _past(name, start):
    return name[len(start):].removeprefix('_') if name == start or name.startswith(start + '_') else None


def _passes(when, tags):
    return set(when.get('all', ())) <= tags and (not when.get('any') or bool(set(when['any']) & tags)) and not set(when.get('none', ())) & tags


def kit(p, there):
    """{a picture's name: (its corner from that of the body's own frame, texels, its dye)} of somebody, by `pieces.rs`. `there(name)` is (the picture's anchor in its
    own corner) or None where the game has no such picture; the body's own is asked for by its frame's name."""
    frames, ms, _ = clips()[p['clip']]
    c, k = frames[p['frame']]
    word_, n = names.frame(c, k)
    own, tags, body = f'{word_}_{p["facing"]}_{n}', set(p['tags']), p['body']
    at = spots(body, c, k, p['facing'])
    corner = there.corner(f'p_{body}_{own}')
    worn = [(i, entries()[i]) for i in p['wear'] if _passes(entries()[i].get('when', {}), tags)]
    poses = {}
    for limb in {e['limb'] for _, e in worn if 'limb' in e}:
        for i, _ in reversed(worn):
            row = next((r for r in rows().get(i, ()) if limb in r['show'] and r.get('clip', p['clip']) == p['clip'] and _passes(r.get('when', {}), tags)), None)
            if row:
                show = row['show'][limb]
                if show:
                    poses[limb] = show if isinstance(show, str) else show[min(p['frame'], len(show) - 1)]
                break
    out, taken, missing = {}, set(), []
    for i, e in reversed(worn):
        if taken & set(e.get('parts', ())):
            continue
        tail, spot = own, tuple(ANCHOR)
        if 'at' in e:
            found = sorted(((_past(t, p['facing']) is None, len(t)), t, v) for name, v in at.items() for t in [_past(name, e['at'])] if t is not None)
            if not found:
                continue
            tail, spot = found[0][1] or p['facing'], found[0][2]
        if 'limb' in e:
            if e['limb'] not in poses:
                continue
            tail = f'{poses[e["limb"]]}_{p["facing"]}'
        if 'loop' in e:
            tail += '_0'
        name = next((n for n in (f'{e["sprite"]}_{body}_{tail}', f'{e["sprite"]}_{tail}') if there(n) is not None), None)
        if name is None:
            missing.append(f'{e["sprite"]}_{tail}')
            continue
        taken |= set(e.get('parts', ()))
        a, s = np.array(there(name), F4), np.array(texels(spot, body, corner), F4)
        out[name] = tuple(int(v) for v in np.floor(s - a + F4.type(.5))), e.get('dye')
    if 'body' not in taken:
        out[f'p_{body}_{own}'] = (0, 0), None
    return out, missing


class Game:
    """The library under the names the game has it by, for some bodies: what `kit` asks of it."""
    def __init__(self, which):
        self.of = {}
        for b in which:
            for home, piece in store.pieces_of((b,)) + [hp for hp in store.pieces_of(('man_lean',)) if hp[0] == 'any' and b != 'giant']:
                if home in (b, 'any'):
                    self.of |= {n: (home, j) for j in store.pictures(home, piece, True) for n in names.names(j, home)}

    def drawn(self, name):
        home, (piece, pose, k, facing) = self.of[name]
        return store.picture(piece, pose, k, facing, 'man_lean' if home == 'any' else home)

    def __call__(self, name):
        return anchor(self.drawn(name), self.of[name][1], self.of[name][0]) if name in self.of else None

    def corner(self, name):
        return self.drawn(name)['box'][:2]


def painted(look, facing, game, **w):
    """[(a picture's name, its corner from that of the body's own frame, texels, its dye as 256 steps)] of somebody by the painter, from back to front."""
    look = {**LOOK, **look}
    body = look['body']
    (clip, k), all_ = compose.order_of(look, facing, **w)
    points = store.points(body)[f'{clip}_{k}_{facing}']
    x0, y0 = store.picture('trunk', clip, k, facing, body)['box'][:2]
    out = []
    for piece, pose, i, f, p in all_:
        d = store.picture(piece, pose, i, f, body)
        sx, sy = compose.place(points, p, d['at'], body)
        dye = compose.dye_for(piece, look)
        out.append((names.names((piece, pose, i, f), home(piece, body, pose))[0], (int(d['box'][0] + sx - x0), int(d['box'][1] + sy - y0)), None if dye is None else rgba(dye)))
    return out


def differs(look, facing, game, **w):
    """What the kit's rules make of somebody that the painter does not, or the other way: [words], none where they are one."""
    theirs = {n: (at, dye) for n, at, dye in painted(look, facing, game, **w)}
    p = person(look, facing, **w)
    ours, missing = kit(p, game)
    ours = {n: (at, p['dyes'].get(dye)) for n, (at, dye) in ours.items()}
    return [f'the game has no {n}' for n in missing] + [f'only the painter has {n}' for n in theirs if n not in ours] + [f'only the kit has {n}' for n in ours if n not in theirs] \
        + [f'{n}: {theirs[n]} by the painter, {ours[n]} by the kit' for n in theirs if n in ours and theirs[n] != ours[n]]


def main():
    import collections
    import crowd
    args = dict(a.split('=', 1) for a in sys.argv[1:])
    which, many = args.get('bodies', 'man_lean').split(','), int(args.get('people', 2000))
    store.current(which)
    bad = 0
    for body in which:
        game, said, first = Game((body,)), collections.Counter(), {}
        for seed in range(many):
            look, facing, w = crowd.someone(body, seed)
            w.pop('beat', None)
            try:
                wrong = differs(look, facing, game, **w)
            except FileNotFoundError as e:
                wrong = [str(e)]
            for x in wrong:
                said[x] += 1
                first.setdefault(x, (seed, facing, w, {k: look.get(k) for k in ('wear', 'hat', 'chest', 'back', 'belt', 'arms', 'legs')}))
            bad += bool(wrong)
        print(f'{body}: {many} people, {sum(said.values())} things that are not the painter\'s', flush=True)
        for x, n in said.most_common(12):
            print('  ', n, x, first[x])
    return int(bad > 0)


if __name__ == '__main__':
    sys.exit(main())
