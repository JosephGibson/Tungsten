"""Which pictures a person is put together from: every piece there is, what it
hangs on, and the frames, turns and holds it is seen in.

A picture is a job, `(piece, pose, k, facing)`: a piece of a person, the frame
or the turn or the hold it is seen in, which of its own pictures where it
moves by itself, and one of the five drawn facings. `jobs()` lists them all
for the body BODY picks (`bodies.py`), a process a body: `home` says whose a
picture is, the body's own or `any`, which every body but the champion shares
and the lean man draws. `bake.py` draws one.

The models of `models/` add their pieces here as they are loaded (`hook.py`).
"""
import bodies
import guns
import warden
import weapons  # noqa: F401 - what these build is listed here by its name
from arms import BEATS, MADE_FOR, PISTOLS, STOW
from fight import *
from shapes import THINGS

# ---- a picture a frame of the body
WEAR = ['smock', 'overall', 'apron', 'coat', 'plate']
LEGS = ['boot_r', 'boot_l', 'piston_r', 'piston_l', 'stilt_r']
FOLLOW = ['trunk'] + WEAR + ['leg_' + l for l in LEGS]
# ---- hung on a point, a picture a facing and a turn
SECOND_AT_HIP = ['st_' + t + '_l' for t in PISTOLS]
ST_BELT = ['st_' + t for t in STOW if STOW[t][0] == 'hips'] + SECOND_AT_HIP
ST_BACK = ['st_' + t for t in STOW if STOW[t][0] == 'chest']
CHEST = ['cape', 'rig', 'conduits', 'flak', 'rosary', 'bandolier', 'satchel', 'lung']
BACK = ['pack', 'organ', 'frame', 'halfcape'] + ST_BACK
BELT = ['kit', 'book', 'office', 'censer', 'keys'] + ST_BELT
GRAFTS = {'eye': 'eye', 'lenses': 'eye', 'ear': 'ear', 'jaw': 'jaw'}   # a piece on the head: its layer
FACES = {'mask': 'mask', 'oculi': 'mask', 'respirator': 'mask', 'goggles': 'mask'}
HATS = {h: 'hat' for h in ('cap', 'cloth_head', 'pilgrim', 'hood', 'cowl', 'visor', 'peaked', 'pot')}
NEAR_HEAD = {}                                                         # and one of a head in pieces: (its layer, what cuts it)
FULL = ('visor',)                                                      # what stands in for the whole head
HUNG = CHEST + BACK + BELT + [*GRAFTS, *FACES, *HATS]
STAND = dict(feet=CLIPS['idle'].poses[0].feet)
TURN = {
    'up': Pose(nod=-0.06, **STAND), 'bowed': Pose(nod=0.74, **STAND),
    'level': Pose(bend=0.08, **STAND), 'bent': Pose(bend=0.37, **STAND),
    'lying': Pose(**vars(CLIPS['lie'].poses[0])),                      # on the back: the head, the chest and the belt alike
}
TURN['low'] = TURN['level']                                            # for what hangs so long from a belt that it lies otherwise on someone low (`LOW_BELT`)
TURN['down'] = TURN['level']                                           # and for what someone at rest has put on the ground beside them: it is where it stands, not on their belt
DOWN = ('st_lantern',)
SKIN, HAIRY, INKED, EYED = [], [], [], []                              # dyed by the skin; by the hair; scars and ink; what no dye reaches
NEEDS_CHEST = []                                                       # what lies on a head and on the shoulders under it
FROM_BEFORE = ['hang_full', 'hang_forked', 'bound_hung']               # what of a beard hangs out over a hood: from behind the hood hides it, and its picture is clear
OWN_FOREARM = {'gaunt': ('L.low', 'H.low')}                            # where a shared forearm does not come out of a body's own rolled sleeve
LOW_BELT = []                                                          # what on a belt is so long that it has a picture of its own for someone sitting, kneeling, crouched or creeping
SMOKES = {'censer': 4, 'lung': 4}                                      # what hangs and never hangs still: so many pictures of its smoke, or of how full it is of breath
OWN_COLOUR = []                                                        # grafts no metal's dye reaches
PADS = []                                                              # a Warden's shoulders: a picture a turn of the chest, and one a stance
# ---- an arm is its own pictures, so that any body can stand, walk or strike with any arms: an upper arm in its sleeve, and what is below the elbow
UPPERS, CUFFED = ('rolled', 'coat'), ('coat',)
BARE = ['flesh_r', 'flesh_l', 'iron_r', 'iron_l', 'hook_l', 'hook_r']
LIMBS = [f'upr_{c}_{d}' for c in UPPERS for d in 'rl'] + [f'{k}_{a}' for a in BARE for k in ('arm', 'hand')] + [f'cuff_{c}_{d}' for c in CUFFED for d in 'rl'] + ['mail_r', 'mail_l']
# ---- what is held: a picture a hold
LOADS = ('crate', 'sack', 'cell')
RIGHT = tuple(t for t in KIND if KIND[t] not in 'BQT')
LEFT = tuple(t for t in KIND if KIND[t] in LEFT_IN)
NO_WARDENS = ('work', 'shovel', 'haul', 'V.dig')                         # what no Warden does, nor the champion
AS_WORN = {c: tuple(f'{c}{k}' for k in range(len(shows(c)))) for c in ('sit', 'lie', 'fall', 'eat', 'throw', 'stoop', 'reach')}      # a claw is never taken off, but for what both hands close on; the left one's never reaches
HELD = {**{t: holds_of(t) for t in RIGHT}, 'hammer': HELD_IN['T'] + tuple(f'work{k}' for k in range(4)), 'shovel': HELD_IN['V'] + tuple(f'V.dig{k}' for k in range(4)), **{t: ('load',) for t in LOADS}, **{t + '_l': LEFT_IN[KIND[t]] for t in LEFT if not t.endswith('shield')}, **{t: LEFT_IN['Q'] for t in LEFT if t.endswith('shield')}}
for t in ('claw', XL + 'claw', 'claw_l', XL + 'claw_l'):
    if t in HELD:
        HELD[t] += tuple(n for c, ns in AS_WORN.items() if c != 'reach' or not t.endswith('_l') for n in ns)
for t in HELD:                                                        # and what a shield-bearer seen from the west has: the same the other way about, in the other hand
    HELD[t] += tuple(n + '~' for n in (HELD[t] if t.endswith('shield') else with_shield(t) if t in KIND else ()))


def worn_hold(name, thing=None, body=BODY):
    """The hold someone in plate has where another has `name`: clear of the shoulders if that one is not; and the champion's, for a thing not made to their size."""
    b, w = (name[:-1], '~') if name.endswith('~') else (name, '')
    if body != 'giant':
        return b + '^' + w if b in OUT_OF_PADS else name
    return b + '-' + w if thing and not thing.startswith(XL) and thing not in MADE_FOR and b + '-' in HOLDS else name


for t in HELD:
    HELD[t] = tuple(dict.fromkeys(HELD[t] + tuple(worn_hold(n, t.removesuffix('_l'), b) for b in ('man_lean', 'giant') for n in HELD[t])))
POSES = {s: arm_poses(s) for s in SIDES}
STILL = ('C.lead', 'L.low', 'H.low', 'S.low', 'M.low', 'X.low', 'C.low', 'P.low', 'N.low', 'L.aim', 'H.aim', 'M.guard', 'C.guard', 'S.guard')      # where a hand is still, loose lightning has three pictures


def held_by(body, t, name):
    """Whether a body is ever drawn with a thing in a hold."""
    if body != 'giant':
        return not t.startswith(XL) and '-' not in name
    if name.startswith('V.dig'):
        return False
    return '^' not in name and (name == worn_hold(name, t.removesuffix('_l'), body) or '-' in name)


def shared(piece):
    """Whether every body but the giant wears the same picture of it: the head and all on it, what is below the elbow and the
    knee, what is held and what is put away. The clothes, the upper arms, and what is on the chest, the back and the belt are each body's own."""
    return not (piece in FOLLOW and not piece.startswith('leg_') or piece.startswith('upr_') or piece in CHEST or piece in BACK and not piece.startswith('st_') or piece in BELT and not piece.startswith('st_'))


def empty(pose):
    """Whether both hands are empty in an arm's pose: they go with the body's own shoulders, and its own trunk hides them."""
    return pose == 'idle' or pose.rstrip('0123456789') in AS_EMPTY


def home(piece, body=BODY, pose=''):
    """Whose a picture is: the body's own, or `any`."""
    if piece.startswith('arm_') and piece.endswith('_l') and pose in OWN_FOREARM.get(body, ()):
        return body
    return body if body == 'giant' or not shared(piece) or piece in LIMBS and empty(pose) or piece.startswith('leg_') and bodies.BODIES.get(body, {}).get('legs', 1) != 1 else 'any'


def turns(piece):
    if piece in PADS:
        return ('level', 'bent', 'lying') + FIGHT
    if piece in CHEST or piece in BACK or piece == 'neck':
        return ('level', 'bent', 'lying')
    if piece in DOWN:
        return ('level', 'down')
    return (('level', 'low', 'lying') if piece in LOW_BELT else ('level', 'lying')) if piece in BELT else ('up', 'bowed', 'lying')


def beats(piece, hold):
    return 3 if piece.removesuffix('_l').removeprefix(XL) in BEATS and hold.rstrip('-^') in STILL else 1


def kind_of(piece):
    return 'body' if piece in FOLLOW else 'limbs' if piece in LIMBS else 'held' if piece in HELD else 'pads' if piece in PADS else 'hung'


def westward(clip, k, facing):
    """A frame of someone the other way about is only ever turned over."""
    return clip != 'fight' or facing in MIRRORED or not FIGHT[k].endswith('~')


def side_of(piece, name=''):
    """Which arm a piece or a held thing is on."""
    s = -1 if piece.endswith(('_l', 'shield')) else 1
    return -s if name.endswith('~') and piece in HELD else s


def worn_by(body, piece):
    """Whether a body is ever seen in a piece. The champion is a Warden and nobody else: plate and its arms, boots, the visor, and what a Warden carries of either size."""
    if body != 'giant':
        return not piece.startswith('st_' + XL)
    return piece in ('trunk', 'plate', 'leg_boot_r', 'leg_boot_l', 'visor', 'neck') or piece.startswith('mail_') or piece in PADS or piece in HELD or piece.startswith('st_') and piece.removeprefix('st_').removesuffix('_l') in KIND


def jobs(facings=FACINGS):
    """Every picture this process's body is put together from, whoever else shares it."""
    out, on = [], lambda ps: [p for p in ps if worn_by(BODY, p)]
    for f in facings:
        for w in on(FOLLOW):
            for c, clip in CLIPS.items():
                if not (w == 'plate' and c in NO_WARDENS):
                    out += [(w, c, k, f) for k in range(len(clip.poses)) if westward(c, k, f)]
        for h in on(HUNG):
            out += [(h, t, k, f) for t in turns(h) for k in range(SMOKES.get(h, 1))]
        for p in PADS:
            out += [(p, t, 0, f) for t in turns(p) if f in MIRRORED or not t.endswith('~')]
        for l in on(LIMBS):
            out += [(l, n, 0, f) for n in POSES[1 if l.endswith('_r') else -1] if not (l.startswith('mail') and n.startswith(NO_WARDENS)) and (f in MIRRORED or not n.endswith('~')) and (l.startswith('mail') or '^' not in n and '-' not in n) and ('^' not in n if BODY == 'giant' else '-' not in n)]
        for h, holds in HELD.items():
            out += [(h, t, k, f) for t in holds if held_by(BODY, h, t) for k in range(beats(h, t)) if f in MIRRORED or not t.endswith('~')]
    return out


def pose_of(piece, name, k):
    """(pose, the point it hangs on, its hold)."""
    kind = kind_of(piece)
    if kind == 'body':
        return CLIPS[name].poses[k], None, None
    if kind == 'hung':
        return TURN[name], 'belt' if piece in BELT else 'neck', None
    if kind == 'pads':
        return TURN[name] if name in TURN else CLIPS['fight'].poses[FIGHT.index(name)], 'rsh' if piece.endswith('_r') else 'lsh', None
    s = side_of(piece, name)
    pose, point = POSES[s][name]
    pose.grip = not pose.free                                              # closed on something
    pose.name = name
    return pose, point, (HOLDS.get(name) if s == 1 else LEFTS.get(name)) if kind == 'held' else None


SAID = ('FOLLOW', 'WEAR', 'LIMBS', 'HELD', 'PADS', 'LOADS', 'CHEST', 'BACK', 'BELT', 'ST_BELT', 'ST_BACK', 'SECOND_AT_HIP', 'GRAFTS', 'FACES', 'HATS', 'NEAR_HEAD', 'FULL', 'NEEDS_CHEST', 'FROM_BEFORE', 'SKIN', 'HAIRY', 'INKED', 'EYED')


def said_of(piece):
    """What the lists say of a piece that its drawing asks: a picture's key has this, and not this file (`store.py`)."""
    return [n for n in SAID if piece in globals()[n]], NEAR_HEAD.get(piece), GRAFTS.get(piece) or FACES.get(piece) or HATS.get(piece)
