"""People put together from the pictures: what each hand has, which arms and
which frame of the body that takes, and what of it all lies over what.

A person is a few words, `LOOK`'s defaults: a body, dyes, and pieces by their
names. How they stand is a few more: `move` the clip and `k` its frame, `tool`
and `off` what the right hand and the left have, `state` `held`, `ready` or
`away`, `act` and `step` a blow or a shot and how far it is, and `west`,
whether what is drawn is turned over after. `hands_of` says what the arms do,
`order_of` lists the pictures from the back to the front, and `together` lays
them on one another. Nothing is drawn here: `store.py` has the pictures.
"""
import json
import pathlib

import bodies
import exact
import store
from bake import *
from sheets import HAIR, scale_of, texels

ALL = tuple(bodies.BODIES)
LOOK = dict(body='man_lean', sex=None, height=1.0, skin='fair', hair='swept', hue='umber', beard=None, scars=(), dye='ochre', dye2='bone', metal='brass',
            wear=('smock',), hat=None, mask=None, grafts=(), arms=('flesh', 'flesh'), legs=('boot', 'boot'), chest=(), back=(), belt=())
# ---- dyes: three numbers each, linear, over what is drawn without colour. A skin's are three: the skin, what is scarred on it, what is inked on it
DYES = {'ochre': (.84, .52, .12), 'woad': (.21, .40, .64), 'black': (.10, .10, .115), 'moss': (.27, .35, .17), 'madder': (.56, .20, .12), 'bone': (1.0, .94, .76),
        'grey': (.20, .20, .207), 'peat': (.27, .19, .12), 'rust': (.70, .27, .09), 'slate': (.22, .27, .33), 'white': (1, 1, 1), 'drab': (.26, .29, .16), 'linen': (1.0, .77, .37),
        'oxblood': (.50, .035, .033),
        # a metal's: what a graft is made of
        'brass': (.70, .50, .20), 'iron': (.27, .26, .275), 'steel': (.62, .63, .65)}
SKINS = {'fair': (.762, .584, .468), 'ruddy': (.72, .42, .30), 'olive': (.52, .37, .23), 'brown': (.27, .155, .095), 'dark': (.150, .088, .058), 'wan': (.80, .76, .66),
         'green': (.30, .425, .165), 'purple': (.185, .085, .245), 'grey': (.105, .105, .118)}                     # and three no one is born with
SCARRED = {'fair': (.84, .64, .50), 'ruddy': (.80, .49, .37), 'olive': (.64, .43, .31), 'brown': (.43, .27, .19), 'dark': (.31, .20, .145), 'wan': (.90, .72, .63), 'green': (.40, .19, .13), 'purple': (.36, .29, .30), 'grey': (.27, .27, .285)}      # a scar's own: a pale ridge beside a dark seam, so one of them is seen on any skin
INKS = {'fair': (.042, .058, .072), 'ruddy': (.042, .052, .062), 'olive': (.032, .042, .052), 'brown': (.018, .021, .027), 'dark': (.36, .36, .33), 'wan': (.05, .066, .08), 'green': (.028, .045, .038), 'purple': (.42, .41, .40), 'grey': (.42, .43, .42)}      # blue-black, and ash on a skin as dark as that
HAIRS = {'jet': (.045, .042, .045), 'umber': (.16, .085, .045), 'chestnut': (.31, .125, .055), 'copper': (.54, .17, .04), 'straw': (.72, .47, .19), 'flax': (.90, .74, .46), 'ash': (.40, .40, .40), 'snow': (.90, .90, .88),
         'green': (.095, .27, .075), 'blue': (.055, .15, .40), 'purple': (.17, .055, .25), 'crimson': (.46, .022, .03)}      # and four from the dyer
BOOTS = {'black': (.215, .42, .74)}                                         # over brown leather: what is left is black, its shine a little cold
SECOND = ('cloth_head', 'hood', 'cowl', 'cape', 'halfcape', 'halfcape_front')                      # take the second dye
METALS = tuple(m for m in ('eye', 'lenses', 'ear', 'jaw', 'frame', 'lung', 'conduits') + tuple(f'{k}_{a}' for a in BARE if not a.startswith('flesh') for k in ('arm', 'hand'))
               + tuple('leg_' + l for l in LEGS if not l.startswith('boot')) if m not in OWN_COLOUR)
UNDYED = ('habit', 'plate', 'mantle', 'hood_down', 'habit_hood')
# ---- what each hand does
TWIST = {'garde': 1, 'garde+': 1, 'lunge': 1, 'through': 1, 'coil': -1}      # a chest turned half way to the next facing wears that facing's pictures
WORN = 'C'                                                             # the kind never put away: a claw is worn
BOTH_AT_IT = ('work', 'shovel', 'haul')                                # but for what both hands close on
BUSY = ('work', 'stoop', 'reach', 'throw', 'shovel', 'haul', 'eat')        # the hands are at it, and what they held is put away
OWN_TOOL = (('work', 'T'), ('shovel', 'V'), ('stoop', 'B'), ('stoop', 'Y'))      # but for what it is done with, and a load that is set down or taken up
AT_REST = ('sit', 'kneel', 'lie', 'eat', 'fall')                           # where nobody has a weapon in the hand
GOES_OUT = ('reach', 'talk')                                               # where a hand is held out, so that nobody has both on a weapon at the ready
TURNED = {'sw': 'se', 'w': 'e', 'nw': 'ne'}                                # what is drawn turned over
ORDER = json.loads((pathlib.Path(__file__).parent / 'order.json').read_text())       # of two things in two hands, whose is drawn first (`order.py`)
OVER = json.loads((pathlib.Path(__file__).parent / 'over.json').read_text())         # in plate, what is drawn after each arm and each held thing, by hold and facing (`plateorder.py`)


def act_of(tool, off):
    """Which row of `ACTS` someone with these two things goes by, and whether the left one is a shield that stands before them."""
    kt, made = KIND.get(tool), tool.removeprefix(XL) if tool else tool       # `made`: of which kind it is, whatever its size
    wall = KIND.get(off) == 'Q' and (not tool or kt in SHIELDED)              # beside anything larger a shield stays on the back
    return 'P2' if made == 'slugger' and not off else 'L2' if made == 'gun' else AS_BROAD.get(kt, kt) if wall else kt, wall


def acts_of(tool, off):
    """That row, and the same of the left one."""
    row, wall = act_of(tool, off)
    return ACTS.get(row, {}), wall


def plan(tool=None, off=None, state='held', move='stand', act=None, step=0, k=0, west=False, **_):
    """(clip, frame, right arm, left arm, [(thing in hand, hold)], [put away], what is seen beside it). `west`: what is
    drawn is turned over, so whoever has a shield is drawn the other way about first, and it stays on their left arm."""
    had, tool = tool, 'shovel' if move == 'shovel' else tool                 # nobody digs without one
    kt, ko, (A, wall) = KIND.get(tool), KIND.get(off), acts_of(tool, off)
    square = kt == 'P' and ko in ('P', 'Q', 'N')                           # a pistol beside another, a shield or a light: turned side-on they would hide it
    fight = lambda n: ('fight', FIGHT.index(n))
    free = f'{move}{k}' if move != 'stand' else 'idle'
    clip, fx, R, L, st = shows('idle' if move == 'stand' else move)[k], '', free, free, 'ready'
    one = move == 'reach' and bool(tool) and not off and A['held'] not in TWO      # one hand is enough to reach with, and the other keeps what it has, or both their load
    busy = move in BUSY and (move, kt) not in OWN_TOOL and not one
    set_down = move in ('lie', 'fall') and kt in ('T', 'V', 'B', 'Y') or move in ('sit', 'kneel') and kt in ('V', 'Y')      # what cannot be put away is laid down out of the way
    keeps = lambda kind: kind == WORN and move not in BOTH_AT_IT
    right = bool(tool) and (keeps(kt) or not busy and (state != 'away' or kt in ('T', 'V', 'B', 'Y')) and not set_down)
    left = bool(off) and ko in OFF and (wall or ko != 'Q') and (keeps(ko) or (move not in BUSY or move == 'reach') and state != 'away')
    if move == 'reach' and not right:
        L = 'idle'
    if right:
        if move == 'work':
            pass
        elif move == 'shovel':
            R = L = f'V.dig{k}'
        elif act and act in A and state != 'away':
            st, R, L, _, fx = A[act][step]
            st = 'ready' if square else st
            clip = fight(st)
        elif state == 'ready' and 'ready' in A:
            st, R, L = A['ready']
            st = 'ready' if square else st
            if move == 'stand' and st:
                clip = fight(st + ('+' if k % 2 else ''))
            elif not L:
                L = free
            elif L != 'rest':
                L = 'rest'
        else:
            R = A['held']
            L = R if R in TWO or R == 'load' else free
        if wall:
            R = BEHIND.get(R, R)
    if R in TWO or R == 'load':                                              # both hands are on it: what the other one had is put away
        L, left = R, False
    elif left:
        O = OFF[ko]
        on = right and (act in A or state == 'ready') and state != 'away' or not tool and state == 'ready'
        L = O['held'] if not on else WALL[st or 'ready'] if wall else O['ready']
        if ko == 'C' and act and kt == 'C':
            L = O['by'].get(R, O['ready'])
        if ko == 'P' and fx == 'flash' or ko == 'P' and R == 'P.kick':
            L = 'kick'
    if move in ('sit', 'lie', 'fall', 'eat', 'throw', 'stoop'):              # a claw goes where the hand it is on does; kneeling it hangs at the side, for on folded hands two of them stand out like wings
        R, L = free if right and kt == WORN else R, free if left and ko == WORN else L
    if move == 'reach' and right and left:                                   # both hands have something, and the one in a claw reaches
        R = free
    hands = ([(tool, R)] if right else []) + ([(off if off.endswith('shield') else off + '_l', L)] if left else [])
    put = [t for t in ([f'st_{had}'] if had in STOW and not (right and had == tool) else []) + ([f'st_{off}' + ('_l' if off in PISTOLS else '')] if off in STOW and not left and off != tool or off in PISTOLS and not left else [])]
    if west and wall and left:
        over = lambda n: n + '~' if n in HOLDS or n in LEFTS else n
        if clip[0] == 'fight':
            clip = fight(FIGHT[clip[1]] + '~')
        R, L, hands = over(L), over(R), [(t, over(h)) for t, h in hands]
    return clip, R, L, hands, put, fx


def settled(move, state):
    """What a clip makes of how someone has their weapon. Creeping or crouched they hold it ready, with a hand held out they have it low, and to sit,
    kneel or lie they put it away."""
    return 'away' if move in AT_REST else 'held' if move in GOES_OUT and state == 'ready' else 'ready' if move in ('sneak', 'crouch') and state == 'held' else state


def hands_of(look, move='stand', state='held', tool=None, off=None, **w):
    """What someone's arms do: `plan`, as they stand and as they are dressed. A sack goes over the shoulder; and in plate each hold stands clear of the
    shoulders, the hands where a thing of its size has them."""
    tool = 'slung' if tool == 'sack' else tool
    clip, R, L, hands, put, fx = plan(tool=tool, off=off, state=settled(move, state), move=move, **w)
    if 'plate' in look.get('wear', LOOK['wear']):
        body = look.get('body', LOOK['body'])
        R, L = worn_hold(R, tool, body), worn_hold(L, tool if L == R else off, body)
        hands = [(t, worn_hold(h, t.removesuffix('_l'), body)) for t, h in hands]
    return clip, R, L, hands, put, fx


def lies(clip, k):
    """Whether they are on their back: asleep, dead, or at the end of a fall."""
    return clip == 'lie' or (clip, k) == ('fall', 3)


def is_seated(clip, k):
    """Whether they have come down on their seat, in the middle of a fall: what is put away at the hip lies on the ground beside them."""
    return (clip, k) == ('fall', 2)


def lamp_down(clip, k):
    """Whether a lantern stands on the ground beside them."""
    return clip in ('sit', 'kneel') or lies(clip, k) or is_seated(clip, k)


def is_low(clip, k):
    """Whether what hangs long from a belt would reach the ground."""
    return clip in LOW or clip in ('stoop', 'fall') and k > 0


def belt_turn(p, clip, k):
    """Which of its pictures something on the belt shows in a frame."""
    hips = turned(clip, k)[2]
    return 'lying' if p.startswith('st_') and is_seated(clip, k) else 'low' if p in LOW_BELT and is_low(clip, k) and hips == 'level' else hips


def turned(clip, k):
    """(the head's turn, the chest's, the belt's) in a frame."""
    if lies(clip, k):
        return 'lying', 'lying', 'lying'
    p = CLIPS[clip].poses[k]
    head, chest = p.lean + p.bend + p.nod, p.lean + p.bend
    return 'bowed' if head > .40 else 'up', 'bent' if chest > .33 else 'level', 'level'


def chest_facing(clip, k, facing):
    """The facing whose pictures a chest wears in a frame: the next one where a stance turns it half way there."""
    name = FIGHT[k] if clip == 'fight' else ''
    by = TWIST.get(name.rstrip('~'), 0) * (-1 if name.endswith('~') else 1)
    return FACINGS[min(max(FACINGS.index(facing) + by, 0), 4)]


# ---- what is worn on the chest, and the sleeves
SLEEVE = {'smock': 'rolled', 'overall': 'rolled', 'coat': 'coat', 'habit': 'coat'}
SLEEVE_OVER = {'bandolier': 'r', 'satchel': 'r', 'plated_ribs': 'rl', 'flak': 'rl', 'straps': 'rl', 'pack_hose': 'rl', 'sling': 'r'}      # what goes round someone under an arm: that sleeve is drawn over it
OVER_ARMS = ('mantle', 'hood_down', 'cape', 'rig', 'halfcape_front', 'flak_pads')        # hung from the neck over both shoulders: no arm is drawn over it but from the elbow
ON_STRAPS = ('pack', 'organ', 'tome')                                    # carried on the back by two straps, a picture on the chest


def chest_of(look, put=()):
    """The things on a chest, each in its order: (what a sleeve is drawn over, what lies on the sleeves, what no arm is drawn over). What is
    listed after a mantle hangs before it."""
    on, plate = list(look['chest']), 'plate' in look['wear']
    if any(b in ON_STRAPS for b in look['back']):
        on.insert(0, 'straps')
    if 'pack' in look['back']:                                               # and what comes over the shoulder from the bottles
        on.insert(on.index('straps') + 1, 'pack_hose')
    if not plate and any(p in ST_BACK for p in put):                         # what is put away on the back hangs by a strap; in plate it is on the pack
        on.insert(next((i for i, c in enumerate(on) if c in OVER_ARMS or c not in SLEEVE_OVER), len(on)), 'sling')
    if 'halfcape' in look['back']:                                           # what holds half a cape on, over whatever else is on the breast
        i = next((i for i, c in enumerate(on) if c in OVER_ARMS), len(on))
        on[i:i] = ([] if plate else ['halfcape_front']) + ['cape_chain']       # and what of it comes over the shoulder: in plate that goes in under the shoulder's
    if 'flak' in on:
        on.append('flak_pads')
    first, mid, last = [], [], []
    for c in on:
        (last if last or c in OVER_ARMS else first if not mid and c in SLEEVE_OVER else mid).append(c)
    return first, mid, last


# ---- the head. A style of hair has another picture under a hat (short, long or tied; none for a bare head) and another in a hood, where only the brow and the cheeks are seen
COVER = {'habit_hood': 'hood', 'cap': 'hat', 'pilgrim': 'hat', 'peaked': 'hat', 'pot': 'hat', 'cloth_head': 'coif', 'hood': 'hood', 'cowl': 'hood', 'visor': 'helm', 'commander': 'coif'}
UNDER_HAT = {'swept': 'short', 'cropped': 'short', 'long': 'long', 'pinned': 'tied', 'mohawk': None, 'topknot': 'topknot', 'spikes': 'short', 'mullet': 'mane', 'matted': 'matted', 'braid': 'braid', 'bob': 'bob', 'tonsure': 'short'}
UNDER_HOOD = {'swept': 'fringe', 'cropped': 'crop', 'long': 'long', 'pinned': 'tied', 'mohawk': None, 'topknot': None, 'spikes': 'crop', 'mullet': 'fringe', 'matted': 'long', 'braid': 'tied', 'bob': 'bob', 'tonsure': 'crop'}
# what hangs out from under what covers a head, each a small picture of its own: hair from a coif, which is tied over the skull alone; a beard over a hood's roll; and what
# is of metal in either, which no hair's dye reaches
FALLS = {'long': 'fall_long', 'matted': 'fall_matted', 'braid': 'fall_braid', 'mullet': 'fall_mane', 'topknot': 'fall_topknot'}
HANGING, ROLLED = {'full': 'hang_full', 'forked': 'hang_forked'}, ('hood', 'cowl', 'habit_hood')
METAL_ON = {'beard_forked': 'bound_forked', 'hang_forked': 'bound_hung', 'hair_braid': 'bound_braid', 'under_braid': 'bound_braid', 'fall_braid': 'bound_braid', 'cowl': 'cowl_band'}
FACE_BY = {'gaunt': '_gaunt', 'man_heavy': '_full', 'woman_heavy': '_full'}             # a body's own face, hollow or full, of either sex
STRAPPED, HANGS = ('lenses', 'goggles', 'mask', 'respirator'), ('long', 'matted', 'mullet', 'braid', 'bob', 'topknot', 'mohawk', 'spikes')
ON_CHEST = ('hood', 'cowl', 'cloth_head', 'habit_hood')                              # what of a head lies on the shoulders and the breast
BEARDS = ('beard_full', 'beard_forked', 'hang_full', 'hang_forked', 'bound_forked', 'bound_hung')


def on_head(n):
    return n != 'neck' and (n in NEAR_HEAD or n in GRAFTS or n in FACES or n in HATS)


def sex_of(look):
    return look['sex'] or ('woman' if look['body'].startswith('woman') else 'man')


def head_of(look):
    """The head's pieces, back to front, as they are drawn under whatever hat it wears."""
    hat, sex = look['hat'], sex_of(look)
    if hat in FULL:
        return []
    f = sex + (look['face'] if look.get('face') is not None else FACE_BY.get(look['body'], ''))      # `face`: another's, or '' for the plain one
    out = [f'face_{f}', f'eyes_{sex}'] + list(look['scars'])
    if look['beard'] and sex == 'man':
        out.append(f'beard_{look["beard"]}')
    style, cover = look['hair'] or 'bald', COVER.get(hat)
    under = UNDER_HAT.get(style, 'short') if cover == 'hat' else UNDER_HOOD.get(style, 'crop')
    if cover == 'coif' and style in FALLS:
        out.append(FALLS[style])
    out.append(f'hair_{style}' if not hat or style == 'bald' else 'hair_bald' if under is None else f'{"under" if cover == "hat" else "hooded"}_{under}')
    return [q for p in out for q in ((p, METAL_ON[p]) if p in METAL_ON else (p,))]


def over_roll(look):
    """What lies over a hat: a cowl's gilt band, which no dye reaches; and what of a beard hangs out over the roll of a hood: no mask on it, nor an iron jaw under it."""
    band = [METAL_ON[look['hat']]] if look['hat'] in METAL_ON else []
    p = HANGING.get(look['beard']) if sex_of(look) == 'man' and look['hat'] in ROLLED and not look['mask'] and 'jaw' not in look['grafts'] else None
    return band + ([] if p is None else [p, METAL_ON[p]] if p in METAL_ON else [p])


def below_hair(look, facing):
    """What on a head the hair is over, seen from behind: the iron jaw always, what is strapped round it where the hair hangs or stands."""
    if facing not in ('ne', 'n') or look['hat'] in FULL:
        return []
    on = list(look['grafts']) + ([look['mask']] if look['mask'] else [])
    return [g for g in on if g == 'jaw' or g in STRAPPED and look['hair'] in HANGS]


# ---- what is put away on the back hangs off its point by a step of its own: a pole goes up its own line when its bearer is low, or it would stand in the ground; and in plate
# all of it is farther out, behind the pack and not in it. {what is worn, or done and in which frame: {thing: units right, ahead, up}}
STEPS = {**{f'kneel{k}': {'halberd': (-2.6, -.2, 7.6), 'crozier': (-2.9, -.2, 8.6)} for k in range(len(CLIPS['kneel'].poses))},
         'stoop2': {'halberd': (-1.8, -.1, 5.2), 'crozier': (-1.1, -.1, 3.2)}, 'fall1': {'halberd': (-1.2, -.1, 3.6), 'crozier': (-.7, -.1, 2.1)},
         'fall2': {'halberd': (-3.7, -.3, 10.8), 'crozier': (-3.1, -.2, 9.2)},
         'plate': {**{t: (0.0, -2.7, 0.0) for t in ('longgun', 'beamgun', 'plasma', 'arc', 'gun')}, **{t: (0.0, -2.8, 0.0) for t in ('sawsword', 'sawaxe')}}}
TIPS = {'level': .08, 'bent': .37}


def step_(v, facing, tip=0.0):
    """So many units (right, ahead, up) of someone's own, their chest tipped ahead by `tip`, as px on the screen."""
    r, f = trace.facing_axes(facing)
    c, s = math.cos(tip), math.sin(tip)
    a, u = v[1] * c + v[2] * s, v[2] * c - v[1] * s
    return screen((v[0] * r[0] + a * f[0], v[0] * r[1] + a * f[1], u))


def step_of(why, thing, t, facing):
    """One of those steps in px, to a third."""
    return tuple(round(q * 3) / 3 for q in step_(STEPS[why][thing], facing, TIPS[t]))


def stepped(p, t, plate, clip, k, facing):
    """The step, px, that something on the back hangs off the neck's point by, or None."""
    n = p.removeprefix('st_').removeprefix(XL)
    if not p.startswith('st_') or t not in TIPS:
        return None
    vs = [step_of(why, n, t, facing) for why in (f'{clip}{k}', 'plate' if plate else '') if n in STEPS.get(why, ())]
    return tuple(sum(v) for v in zip(*vs)) if vs else None


# ---- what lies over what
AIMED = ('aim', 'kick', 'rack')


def aimed(name):
    return name.replace('^', '').replace('-', '').replace('~', '').rstrip('12').split('.')[-1] in AIMED


def aimed_last(look, facing, all_):
    """What is aimed lies on both arms; seen from behind all of it comes before the head, seen from before after it, but under a brim."""
    front = lambda p: store.flags(*p[:4], look['body'])[0]
    things_ = [p for p in all_ if kind_of(p[0]) == 'held' and aimed(p[1]) and front(p)]
    if not things_:
        return all_
    behind = facing in ('ne', 'n')
    lows = [p for p in all_ if p[0].startswith(('arm_', 'hand_', 'cuff_')) and front(p)]
    brim = [p for p in all_ if p[0] == look['hat'] and (behind or COVER.get(p[0]) == 'hat')]
    hip = all(p[1].startswith('H.') for p in things_)                          # from the hip it lies under a mantle's hem from everywhere
    worn = [p for p in all_ if p[0] in CHEST and p[0] != 'satchel' and (behind or hip and p[0] in OVER_ARMS)]
    late = lows + things_
    heads = [p for p in all_ if on_head(p[0]) and p not in brim] if behind or worn else []
    gone = late + brim + worn + heads
    return [p for p in all_ if p not in gone] + late + worn + heads + brim


def by_solids(look, facing, all_):
    """Someone in plate from the shoulders up, in the order the solids lie: an arm and what is in the hand each before the pads and the head that are nearer than it, and after the others."""
    table = OVER['giant' if look['body'] == 'giant' else 'any']
    front = lambda p: store.flags(*p[:4], look['body'])[0]
    held_ = [p for p in all_ if kind_of(p[0]) == 'held' and front(p)]
    arms_ = [p for p in all_ if p[0].startswith('mail_') and front(p)]
    pads_ = [p for p in all_ if p[0] in PADS]
    if not arms_ and not held_:
        return all_
    code = {}
    for p in held_:
        n = p[1].replace('-', '')
        v = table.get(f'{p[0]}_{p[1]}_{facing}') or table.get(f'{XL}{p[0]}_{n}_{facing}') or '||'
        code[p], *of_arm = v.split('|')
        for a in arms_:
            if a[1] == p[1]:
                code[a] = of_arm['rl'.index(a[0][-1])]
    for a in arms_:
        code.setdefault(a, table.get(f'{a[0]}_{a[1]}_{facing}', ''))
    moving = [p for p in all_ if p in arms_ or p in held_]                       # in the order they have now: whose hand is first is known already
    late = [p for p in pads_ if any(p[0][-1] in code[x] for x in moving)]
    heads = [p for p in all_ if on_head(p[0])]
    brim = [p for p in heads if p[0] == look['hat'] and COVER.get(p[0]) == 'hat' and any(aimed(x[1]) and 'h' not in code[x] for x in held_)]      # what is aimed is under a brim
    if not late and not brim and not any('h' in code[x] for x in moving):
        return all_
    at = {p: i for i, p in enumerate(all_)}
    body_ = next(i for p, i in at.items() if p[0] == 'plate')
    packs = [p for p in all_ if p[0] in BACK and at[p] > body_]                # on the back, seen from behind

    def weave(xs, pads):
        """Each pad right after the last of what it is over."""
        out = []
        for i, x in enumerate(xs):
            out += [x] + [p for p in pads if p[0][-1] in code[x] and not any(p[0][-1] in code[y] for y in xs[i + 1:])]
        return out
    under_, over = [x for x in moving if 'h' in code[x]], [x for x in moving if 'h' not in code[x]]
    of_over = [p for p in late if any(p[0][-1] in code[x] for x in over)]
    free = [x for x in over if x in held_ and not code[x] and packs and at[x] > at[packs[-1]]]        # held over all of it, over the pack too
    gone = set(moving + late + heads + packs)
    return ([p for p in all_ if p not in gone] + weave(under_, [p for p in late if p not in of_over]) + [p for p in heads if p not in brim]
            + weave([x for x in over if x not in free], of_over) + brim + packs + free)


def laid(look, facing, all_):
    """Someone on their back with their feet towards us: the chest is nearer than the head, so the head and the neck are drawn first and the body over them.
    What rests on the breast stays on top: a hood, and a long beard with nothing over it."""
    if facing not in ('s', 'se'):
        return all_
    over = [p for p in all_ if p[0] in ON_CHEST or p[0] in METAL_ON.values() and look['hat'] in ON_CHEST or p[0] in BEARDS and not look['mask'] and 'jaw' not in look['grafts']]
    heads = [p for p in all_ if (p[0] == 'neck' or on_head(p[0])) and p not in over]
    return heads + [p for p in all_ if p not in heads and p not in over] + over


def first_of(hands, facing, body='man_lean'):
    """Of what two hands hold, whose is drawn first: 'r' or 'l', the arm it is on; and whether even before the near arm
    and the head, as what is wholly beyond the body is."""
    (t, h), (o, i) = hands
    plain = lambda n: n.replace('^', '').replace('-', '')
    v = ORDER.get(f'{t.removeprefix(XL)}_{plain(h)}|{o.removeprefix(XL)}_{plain(i)}|{facing}')
    if v is None:
        d = [store.flags(p, n, 0, facing, body)[2] for p, n in hands]
        v = ('rl' if side_of(t, h) == 1 else 'lr')[int(d[0] > d[1])]
    return v.lower(), v.isupper()


def order_of(look, facing, beat=0, **w):
    """[(piece, pose, which of its own pictures, facing, the point it hangs on or None)], back to front. A point is a name of `store.own_points`'s, or one and a
    step from it, px. `beat`: which of its pictures what moves by itself is on."""
    look = {**LOOK, **look}
    body, wear, arms, legs = look['body'], tuple(look['wear']), look['arms'], look['legs']
    (clip, k), R, L, hands, put, _ = hands_of(look, **w)
    name = FIGHT[k] if clip == 'fight' else ''
    other = any(h.endswith('~') for _, h in hands)                           # drawn the other way about: the arms change sides
    nod, bend, _ = turned(clip, k)
    f2, whole, long_ = chest_facing(clip, k, facing), 'plate' in wear, any(SLEEVE.get(x) == 'coat' for x in wear)
    pads = [(p, name if clip == 'fight' else bend) for p in PADS] if whole else []
    belt = tuple(look['belt']) + tuple(p for p in put if p in BELT)
    back = tuple(look['back']) + tuple(p for p in put if p in BACK)
    out = []
    follow = lambda p: out.append((p, clip, k, facing, None))

    def hang(p, t, f=facing, b=0):
        point = 'belt' if p in BELT else 'neck' if kind_of(p) == 'hung' else pose_of(p, t, 0)[1]
        if point in ('rsh', 'lsh') and body not in ('man_lean', 'giant') and shared(p) and not empty(t) and p not in PADS:
            point = 'l' + point
        step = stepped(p, t, whole, clip, k, f) if p in ST_BACK else None
        out.append((p, t, b, f, (point, *step) if step else point))
    moved = lambda p: beat if beat < SMOKES.get(p, 1) else 0                    # which of its pictures what moves of itself is on
    flat = lies(clip, k)
    if 'st_lantern' in belt and lamp_down(clip, k):                           # put down beside them, and farther off than they are from every side that is drawn
        out.append(('st_lantern', 'down', 0, facing, None))
        belt = tuple(b for b in belt if b != 'st_lantern')
    limbs_ = []                                                          # (piece, pose)
    for s, pose, a in ((0, R, arms[other]), (1, L, arms[1 - other])):
        d = 'rl'[s]
        if whole:
            limbs_.append((f'mail_{d}', pose))
        else:
            limbs_.append((f'upr_{"coat" if long_ else "rolled"}_{d}', pose))
            limbs_ += [(f'hand_{a}_{d}', pose), (f'cuff_coat_{d}', pose), (f'cuff_trim_{d}', pose)] if long_ else [(f'arm_{a}_{d}', pose)]
    held = [(p, t, beat if beat < beats(p, t) else 0) for p, t in hands]
    fl = lambda p, t, b=0: store.flags(p, t, b, facing, body)
    ups, lows = [l for l in limbs_ if l[0].startswith('upr')], [l for l in limbs_ if not l[0].startswith('upr')]
    deep = lambda l: fl(*l)[2]
    for p, t, b in held:
        if not fl(p, t, b)[0]:
            hang(p, t, b=b)
    behind = not flat and away(f2)
    if not behind and not flat:
        for b in back:
            hang(b, bend, f2)
    hidden_ = ''.join(l[0][-1] for l in lows if not fl(*l)[0])                   # an arm so far behind the body that it is drawn before it: what hangs at its hip is farther still
    at_hip = [b for b in belt if b.startswith('st_') and ('l' if (STOW[b[3:].removesuffix('_l')][1][0] > 0) == b.endswith('_l') else 'r') in hidden_] if whole else []
    for b in at_hip:
        hang(b, belt_turn(b, clip, k))
    for l in sorted(lows, key=deep) + sorted(ups, key=deep):
        if not fl(*l)[0]:
            hang(*l)
    groups, early = [(lows, held)], False                                  # what is below the elbow and in the hand: both arms together, or the farther arm's first
    if len(held) == 2:
        first, early = first_of(hands, facing, body)
        groups = [([l for l in lows if l[0].endswith('_' + d)], [h for h in held if side_of(h[0], h[1]) == (1 if d == 'r' else -1)]) for d in (first, 'rl'['lr'.index(first)])]
    elif held and facing == 'n' and held[0][1].strip('^-') == 'S.cut3':      # at the end of a cut a blade is before its bearer, and seen from behind the other arm is over it
        groups = [([], held), (lows, [])]

    def low(ls):
        for l in sorted(ls, key=deep):
            if fl(*l)[0]:
                hang(*l)

    def has(hs):
        for p, t, b in hs:
            if fl(p, t, b)[0]:
                hang(p, t, b=b)
    if not whole:
        follow('trunk')
        hang('neck', bend)
        for d in store.points(body)[f'{clip}_{k}_{facing}']['legs']:
            follow(f"leg_{legs['rl'.index(d)]}_{d}")
    for p, t in pads:
        if not fl(p, t)[0]:
            hang(p, t)
    if whole:                                                              # what stands in the plate's collar is the wearer's own
        hang('neck', bend)
    for x in wear:
        follow(x)
    for b in belt:
        if b not in at_hip:
            hang(b, belt_turn(b, clip, k), b=moved(b))
    if early:
        low(groups[0][0])
        has(groups.pop(0)[1])
    for p, t in pads:
        if fl(p, t)[0]:
            hang(p, t)
    first_, mid, last_ = chest_of(look, put)
    late = ''.join(SLEEVE_OVER[c] for c in first_)
    slung = facing in ('ne', 'n') and any(SLEEVE_OVER[c] == 'r' for c in first_)       # from behind a strap lies on the shoulder it hangs from: the left sleeve goes under it
    for side in (False, True):
        for l in sorted(ups, key=deep):
            if fl(*l)[0] and (not fl(*l)[1] or slung and l[0][-1] == 'l') and (l[0][-1] in late) == side:
                hang(*l)
        for c in mid if side else first_:
            hang(c, bend, f2, moved(c))
    for l in sorted(ups, key=deep):
        if fl(*l)[1] and not (slung and l[0][-1] == 'l' and fl(*l)[0]):
            hang(*l)
    for c in last_:
        hang(c, bend, f2, moved(c))
    under_, hung_ = below_hair(look, facing), []
    for p in head_of(look):
        if under_ and p.startswith(('hair_', 'under_', 'hooded_', 'fall_')):
            for g in under_:
                hang(g, nod)
            under_, hung_ = [], under_
        hang(p, nod)
    if look['hat'] not in FULL:
        for g in look['grafts']:
            if g not in hung_:
                hang(g, nod)
        if look['mask'] and look['mask'] not in hung_:
            hang(look['mask'], nod)
    if look['hat']:
        hang(look['hat'], nod)
        for p in over_roll(look):
            hang(p, nod)
    if len(groups) == 2:
        low(groups[0][0])
        has(groups.pop(0)[1])
    low(groups[0][0])
    if behind:                                                            # what is on the back is over an arm, and under what the nearer hand holds
        for b in back:
            hang(b, bend, f2)
    has(groups[0][1])
    out = by_solids(look, facing, out) if pads else aimed_last(look, facing, out)
    return (clip, k), laid(look, facing, out) if flat else out


# ---- one picture of them
def dye_for(piece, look):
    """The three numbers a piece is multiplied by, or None."""
    wear = look['wear']
    if piece in SKIN or piece.startswith(('arm_flesh', 'hand_flesh')):
        return SKINS[look['skin']]
    if piece in HAIRY:
        return HAIRS[look['hue']]
    if piece in INKED:
        return (INKS if piece.startswith('ink_') else SCARRED)[look['skin']]
    if piece.startswith('leg_boot') and look.get('boots') and wear and not {'braced', 'shin'} & set(look['legs']):      # those two are drawn with a brown boot of their own
        return BOOTS[look['boots']]
    if piece.startswith('cuff_trim'):
        return DYES[look['metal']]
    if piece.startswith(('upr', 'cuff')):
        return DYES['oxblood' if 'habit' in wear else look['dye']]
    if piece in UNDYED or piece in EYED:
        return None
    if piece in WEAR and piece != 'apron':
        return DYES[look['dye']]
    return DYES[look['dye2']] if piece in SECOND else DYES[look['metal']] if piece in METALS else None


def dyed(img, glow, dye):
    a = img.astype(np.float64) / 255
    if dye is not None:
        a[..., :3] = np.where(glow[..., None], a[..., :3], exact.raised(exact.raised(a[..., :3], 2.2) * np.array(dye), 1 / 2.2))
    return a


def place(points, p, at, body):
    """Where a picture that hangs on `p` from its own point `at` goes on a body's frame, texels."""
    if p is None:
        return 0, 0
    to = points[p] if isinstance(p, str) else (points[p[0]][0] + p[1], points[p[0]][1] + p[2])
    return tuple(math.floor(a - b + .5) for a, b in zip(texels(to, body), texels(at, body, hair=HAIR)))


PAD = 96                                                              # texels about a body's frame, for what reaches out of it


def together(look, facing, **w):
    """The person as one picture, unlit: (RGBA floats, normals as bytes, what glows), the ground point at the middle of the width and
    `PAD` + 198 texels down (the giant's frame is larger by his scale)."""
    look = {**LOOK, **look}
    if facing in TURNED:
        a, n, g = together(look, TURNED[facing], west=True, **w)
        n = n[:, ::-1].copy()
        n[..., 0] = 255 - n[..., 0]
        return a[:, ::-1], n, g[:, ::-1]
    body = look['body']
    K = scale_of(body)
    W, H = round(SIZE[0] * K) + 2 * PAD, round(SIZE[1] * K) + 2 * PAD
    img, nrm, glo = np.zeros((H, W, 4)), np.full((H, W, 4), (128, 128, 255, 255), np.uint8), np.zeros((H, W), bool)
    (clip, k), all_ = order_of(look, facing, **w)
    points = store.points(body)[f'{clip}_{k}_{facing}']
    for piece, t, i, f, p in all_:
        d = store.picture(piece, t, i, f, body)
        sx, sy = place(points, p, d['at'], body)
        x0, y0, x1, y1 = (int(v) + s + PAD for v, s in zip(d['box'], (sx, sy, sx, sy)))
        cx0, cy0, cx1, cy1 = max(x0, 0), max(y0, 0), min(x1, W), min(y1, H)
        if cx1 <= cx0 or cy1 <= cy0:
            continue
        cut_ = (slice(cy0 - y0, cy1 - y0), slice(cx0 - x0, cx1 - x0))
        a, g = dyed(d['img'][cut_], d['glow'][cut_], dye_for(piece, look)), d['glow'][cut_]
        on = a[..., 3] > 0
        s_ = (slice(cy0, cy1), slice(cx0, cx1))
        img[s_][on], nrm[s_][on], glo[s_][on] = a[on], d['nrm'][cut_][on], g[on]
    h = look['height']
    if h != 1.0:                                                             # nearest, as the engine draws it
        yy = np.minimum((np.arange(round(H * h)) + .5) / h, H - 1).astype(int)
        xx = np.minimum((np.arange(round(W * h)) + .5) / h, W - 1).astype(int)
        img, nrm, glo = img[yy][:, xx], nrm[yy][:, xx], glo[yy][:, xx]
    return img, nrm, glo
