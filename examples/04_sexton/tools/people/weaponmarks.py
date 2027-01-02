"""What is painted on a thing in the hand, in the thing's own terms: `x` along
it, `y` up, `z` across. Here is what any of them has; each one's own marks stand
beside what builds it, over `@marked`.
"""
import exact
from marks import *

SOFT = ('w_slip', 'w_wax', 'w_arc', 'w_fire', 'w_rune', 'w_lit', 'w_core', 'w_jar', 'w_gem', 'w_cable', 'w_pull', 'w_vent', 'w_red', 'w_redlens', 'w_tip', 'w_glass', 'w_bore', 'w_mouth', 'w_slot', 'w_blue', 'w_eye', 'w_port', 'w_heat', 'w_phos', 'w_line')
MARKS = {}                                                                 # a thing: what marks it, fn(on, face, top, x, y, z, r, shift, over)


def marked(fn):
    """Over `on_<thing>`, its own marks."""
    MARKS[fn.__name__[3:]] = fn
    return fn


def dot(x, y, at, r=.24):
    d = np.zeros(x.shape, bool)
    for a, b in at:
        d |= exact.hypot(x - a, y - b) < r
    return d


def dash(x, a0, a1, step, wide, at=0.0):
    return (x > a0) & (x < a1) & (np.mod(x - a0 - at, step) < wide)


def grain(r, seed=5, k=.35):
    return ink.noise(np.stack([r[..., 0] * k, r[..., 1] * 2.4, r[..., 2] * 1.4], -1), 1.0, seed)


def rust(r, k=.60, seed=33):
    return fbm(r, .42, seed) > k


def weapon(frame, on, shift, over):
    names = {n.split('#')[0] for n in frame.names if n.startswith('w_')} - set(SOFT)
    if not names:
        return
    r = frame.rest
    x, y, z = r[..., 0], r[..., 1], r[..., 2]
    hard = on(*names)
    face = np.abs(frame.rest_normal[..., 2]) > .72                       # what shows its flat to either side
    top = frame.rest_normal[..., 1] > .72
    any_, lit_ = rims(frame.part, hard)
    shift += np.where(lit_, .9, 0) - np.where(any_ & ~lit_, .3, 0)
    shift += np.where(hard, (fbm(r, .5, 41) - .5) * .8, 0)
    shift -= np.where(hard & (fbm(r, 1.1, 43) > .70), .9, 0)              # knocks
    shift += np.where(hard & (np.abs(fbm(r, .8, 47) - .5) < .012), 1.5, 0)     # scratches
    for w in ('w_grip', 'w_wrap', 'w_hand', 'w_hilt'):
        m = on(w)
        shift -= np.where(m & (np.mod(x + .8 * y + .3 * z, .84) < .30), 1.2, 0)
        shift += np.where(m & (np.mod(x + .8 * y + .3 * z, .84) > .62), .7, 0)
    s = on('w_slip')
    over[s & face & (np.mod(x, .66) < .27) & (ink.noise(np.stack([y * 2.1, np.floor(x / .66) * 3.1, x * 0], -1), 1.6, 7) > .30)] = 'ink'
    m = on('w_ring', 'w_cap', 'w_rim')
    shift += np.where(m & lit_, .6, 0)
    m = on('w_arc')                                                       # white at its heart
    shift += np.where(m, 1.4 * (fbm(r, 1.3, 71) > .42), 0)
    thing = frame.piece.removeprefix('st_').removeprefix(XL).removesuffix('_l')
    if thing in MARKS:
        MARKS[thing](on, face, top, x, y, z, r, shift, over)
    over[on('w_rim', 'w_cuff') & (frame.rest_normal[..., 0] < -.7) & (x < -5.5)] = 'ink'                   # where the arm goes in


def holster(on, x, y, r, shift, over):
    m = on('w_holster', 'w_sheath')
    shift[m] += ((fbm(r, .9, 9) - .5) * 1.4)[m]
    over[m & (np.mod(x, .62) < .26) & (np.abs(np.abs(y - 1.4) - 1.05) < .16)] = 'page'


@marked
def on_crozier(on, face, top, x, y, z, r, shift, over):
    shift += np.where(on('w_pole'), (fbm(r, .7, 9) - .5) * 1.4, 0)
    over[on('w_ring') & (fbm(r, .7, 51) > .74)] = 'verdigris'


@marked
def on_halberd(on, face, top, x, y, z, r, shift, over):
    shift[on('w_pole') & (np.mod(x, 1.9) < .2)] -= 1.0


@marked
def on_claw(on, face, top, x, y, z, r, shift, over):
    shift[on('w_cuff') & (np.abs(np.mod(x, 1.05) - .5) < .13)] -= 1.7


@marked
def on_maul(on, face, top, x, y, z, r, shift, over):
    m = on('w_iron', 'w_yoke')
    over[m & rust(r, .70, 35)] = 'rusted'
    shift[on('w_studs')] += .5
    over[on('w_studs') & rust(r, .76, 36)] = 'rusted'
    m = on('w_spike')
    over[m & rust(r, .70, 38)] = 'rusted'
    over[on('w_strip') & (np.mod(x, 1.2) < .38)] = 'steel'
    m = on('w_studs')                                                     # dark where a spike leaves the drum
    shift[m & (exact.hypot(y, z) < 2.70)] -= 2.4
