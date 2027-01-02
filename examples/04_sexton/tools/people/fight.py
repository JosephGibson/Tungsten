"""How people stand, hold and strike: a body's stances; an arm's poses, each by
what is in the hand and what is being done with it; where the held thing goes;
and the actions, with their times.

Terms are a person's own: right, ahead, up. A thing's own: `a` along it away
from the hand, `b` its upper side or its edge. A hold is named by its kind's
letter and what it does (`S.guard`). `^` after it: clear of a Warden's
shoulders. `-`: a thing of ordinary size in the champion's hands. `~`: the
other way about, for a shield-bearer seen from the west. A stance's `+` is the
breath of someone waiting.
"""
import copy
import json
import pathlib

from clips import *


LEFT_ON = {1: stand(1, 0.9, -2.8, 0.42), -1: stand(-1, 0.7, 3.8, 0.05)}
PUSHED = {1: on_toe(1, 0.9, -2.6, -0.34, 0.30), -1: stand(-1, 0.7, 3.8, 0.05)}

# ---- the body: eight stances everybody shares, whatever they fight with
STANCE = {
    'ready': dict(hip=(0.0, 0.3, -1.0), lean=0.05, bend=0.15, yaw=-0.30, nod=-0.14, turn=0.27, feet=LEFT_ON),
    'coil': dict(hip=(0.6, -1.0, -1.3), lean=-0.01, bend=0.10, yaw=-0.62, hipyaw=-0.25, nod=-0.08, turn=0.72, feet=LEFT_ON),
    'mid': dict(hip=(0.0, 1.0, -1.4), lean=0.10, bend=0.18, yaw=0.06, nod=-0.22, turn=-0.05, feet=LEFT_ON, wind=(0.0, -0.8)),
    'through': dict(hip=(-0.4, 1.9, -1.9), lean=0.15, bend=0.24, yaw=0.55, hipyaw=0.22, nod=-0.28, turn=-0.62, feet=PUSHED, wind=(0.4, -1.2)),
    'high': dict(hip=(0.0, -0.4, -0.75), lean=-0.07, bend=-0.14, yaw=-0.06, nod=0.10, turn=0.05, feet={1: stand(1, 0.9, -2.8, 0.42), -1: stand(-1, 0.7, 3.4, 0.05)}),
    'slam': dict(hip=(0.0, 1.0, -4.8), lean=0.30, bend=0.44, yaw=0.0, nod=-0.46, feet={1: on_toe(1, 1.0, -5.0, -0.55, 0.25), -1: stand(-1, 1.1, 5.8, 0.12)}, wind=(0.0, -1.8)),
    'garde': dict(hip=(0.0, -0.3, -1.5), lean=0.0, bend=0.05, yaw=0.62, hipyaw=0.36, nod=-0.06, turn=-0.90, feet={1: stand(1, -0.4, 3.8, 0.0), -1: stand(-1, 0.2, -3.4, 1.05)}),
    'lunge': dict(hip=(0.0, 3.2, -4.4), lean=0.12, bend=0.05, yaw=0.72, hipyaw=0.40, nod=-0.14, turn=-1.05, feet={1: stand(1, -0.4, 8.8, 0.0), -1: on_toe(-1, 0.3, -5.6, -0.40, 0.7)}, wind=(0.0, -1.6)),
}
for k_ in STANCE.values():                                              # a turn is written here as they feel it: ahead with the right shoulder is more
    for t_ in ('yaw', 'hipyaw', 'turn'):
        if t_ in k_:
            k_[t_] = -k_[t_]
STANCES = tuple(STANCE)
# what holds are drawn against when nobody fights: the idle's chest, square on
STANCE['stand'] = dict(hip=(-0.35, 0.0, -0.15), bend=0.10, roll=0.03, nod=-0.10, feet={1: stand(1, 0.5, 0.9, 0.22), -1: stand(-1, 0.0, -0.4, 0.12)})
STANCE.update({f'dig{k}': {n: v for n, v in vars(p).items() if n not in ('hands', 'free')} for k, p in enumerate(CLIPS['shovel'].poses)})      # a shovel's holds are its clip's own


def flipped(k):
    """A stance as someone left-handed takes it."""
    m = dict(k)
    for t in ('hip', 'wind'):
        if t in m:
            m[t] = (-m[t][0],) + tuple(m[t][1:])
    for t in ('yaw', 'hipyaw', 'turn', 'roll'):
        if t in m:
            m[t] = -m[t]
    neg = lambda v: (-v[0],) + tuple(v[1:])
    turn_ = lambda M: tuple(tuple(M[i][j] * (-1 if (i == 0) != (j == 0) else 1) for j in range(3)) for i in range(3))
    m['feet'] = {-s: (neg(a), neg(b), turn_(M)) for s, (a, b, M) in k['feet'].items()}
    return m


OUT_R, OUT_L, LOW_R, LOW_L = (0.9, -0.5, -0.4), (-0.9, -0.5, -0.4), (0.5, -0.9, -0.2), (-0.5, -0.9, -0.2)


class Hold:
    """An arm pose. `at` where the right fist is, or the left for a left hand's
    own; `a`, `b` how the thing in it lies; `two`: how far along `a` the other
    fist is; `grip`: which part of the thing, along `a`, the first fist closes on."""

    def __init__(self, stance, at, a=None, b=None, two=None, grip=0.0, hint=None, hint2=None, side=1, off=(0., 0., 0.)):
        self.stance, self.at, self.side, self.two, self.grip = stance, at, side, two, grip
        self.a = unit(a) if a else None
        if b:                                                        # square to `a`
            b = minus(b, times(self.a, inner(b, self.a)))
            self.b = unit(b)
        self.hint, self.hint2, self.off = hint or (OUT_R if side == 1 else OUT_L), hint2 or (OUT_L if side == 1 else OUT_R), off

    def pose(self):
        hands = {self.side: (self.at, self.hint)}
        if self.two is not None:
            hands[-self.side] = (plus(plus(self.at, times(self.a, self.two)), self.off), self.hint2)
        return Pose(**{**STANCE[self.stance], 'hands': hands})

    def origin(self):
        """Where the thing's own (0, 0, 0) is."""
        return minus(self.at, times(self.a, self.grip))


def wall(stance, at, n, hint, up=0.0):
    """A shield's: its grip at `at`, its face toward `n`, its top tipped back by `up`."""
    n = unit((n[0], n[1], up))
    across = unit(cross(Z, n))
    return Hold(stance, at, across, cross(n, across), side=-1, hint=hint)


H = Hold
LG = 5.6                                                              # a long gun's hands, how far apart
HOLDS = {
    # ---- a pistol: low by the thigh, aimed, and its kick; in one hand side-on, or in both
    'P.low': H('stand', (6.0, 2.9, 19.5), (-.02, .46, -.89), (0, .89, .46), hint=LOW_R),
    'P.aim': H('garde', (1.7, 14.6, 32.6), (0, 1, .02), (.06, 0, 1), hint=(.7, -.1, -.8)),
    'P.kick': H('garde', (1.9, 13.5, 34.0), (.02, .92, .39), (.06, -.39, .92), hint=(.7, -.1, -.8)),
    'P.aim2': H('ready', (3.6, 12.4, 31.9), (-.03, 1, .02), (0, 0, 1), two=-.35, off=(-1.0, -.2, -.7), hint=(.9, -.2, -.6), hint2=(-.9, -.2, -.6)),
    'P.kick2': H('ready', (3.7, 11.3, 33.3), (-.02, .93, .36), (0, -.36, .93), two=-.35, off=(-1.0, -.2, -.7), hint=(.9, -.2, -.6), hint2=(-.9, -.2, -.6)),
    # ---- a long gun: low across the body, or the muzzle up; at the shoulder; its kick; the pump drawn back
    'L.low': H('stand', (4.3, 4.3, 24.0), (-.80, .33, -.50), (-.44, .10, .89), two=LG, hint=(.42, -.95, -.35), hint2=(-.8, -.3, -.6)),
    'L.aim': H('ready', (2.6, 8.2, 33.2), (-.05, 1, .0), (0, 0, 1), two=LG, hint=(.72, -.15, -.9), hint2=(-.5, .1, -.9)),
    'L.kick': H('ready', (2.7, 7.2, 33.7), (-.05, .985, .16), (0, -.16, .985), two=LG, hint=(.72, -.15, -.9), hint2=(-.5, .1, -.9)),
    'L.rack': H('ready', (2.6, 8.0, 33.2), (-.05, .996, .06), (0, -.06, 1), two=LG - 2.0, hint=(.72, -.15, -.9), hint2=(-.5, .1, -.9)),
    # ---- one too heavy or too hot for the shoulder: at the waist, and from the hip
    'H.low': H('stand', (4.6, 4.2, 22.6), (-.90, .40, -.16), (-.16, .05, .98), two=LG - .8, hint=(.45, -.95, -.2), hint2=(-.8, -.3, -.6)),
    'H.aim': H('ready', (4.7, 5.4, 24.6), (-.17, .98, .05), (.1, -.05, 1), two=LG - .8, hint=(.34, -1, -.30), hint2=(-.7, -.1, -.7)),
    'H.kick': H('ready', (4.8, 4.2, 25.0), (-.16, .965, .20), (.1, -.2, 1), two=LG - .8, hint=(.34, -1, -.24), hint2=(-.7, -.1, -.7)),
    # ---- a blade in one hand: point down; the guard; a cut across; a blow from overhead
    'S.low': H('stand', (5.9, 1.9, 19.4), (.10, .70, -.71), (.16, -.71, -.70), hint=LOW_R),
    'S.guard': H('ready', (7.0, 8.0, 24.6), (.10, .56, .82), (-.08, .82, -.56), hint=(.6, -.6, -.8)),
    'Q.guard': H('ready', (7.2, -.6, 33.2), (.20, -.30, .93), (.10, .93, .30), hint=(.9, -.6, -.6)),                    # behind a shield: over the shoulder
    'S.cut1': H('coil', (7.6, -3.6, 35.6), (.42, -.44, .79), (.62, .78, .10), hint=(.9, -.6, -.3)),
    'S.cut2': H('mid', (4.8, 11.2, 31.2), (.56, .72, .41), (-.78, .40, -.48), hint=(.7, -.1, -.9)),
    'S.cut3': H('through', (-3.7, 9.6, 21.2), (-.66, .38, -.65), (-.60, .10, -.79), hint=(.8, .1, -.6)),
    'S.hew1': H('high', (6.4, -6.4, 42.4), (.04, -.60, .80), (.05, .80, .60), hint=(1, -.2, -.1)),
    'S.hew2': H('mid', (2.6, 11.8, 34.6), (.02, .78, .62), (0, .62, -.78), hint=(.9, .1, -.4)),
    'S.hew3': H('slam', (1.6, 15.8, 16.6), (-.08, .86, -.50), (0, -.50, -.86), hint=(.9, -.1, .1)),
    # ---- a point: side-on, drawn back, and the lunge; a knife's, square on
    'D.guard': H('garde', (2.8, 9.6, 28.0), (-.10, .965, .24), (0, .24, -.97), hint=(.6, -.3, -.8)),
    'D.draw': H('garde', (3.8, 6.0, 29.6), (-.12, .99, .06), (0, .06, -1), hint=(.35, -.9, -.6)),
    'D.lunge': H('lunge', (1.9, 20.0, 29.4), (-.02, 1, .05), (0, .05, -1), hint=(.6, -.1, -.8)),
    'K.guard': H('ready', (3.9, 8.8, 23.8), (-.34, .80, .50), (-.1, .5, -.86), hint=(.45, -.8, -.6)),
    'K.stab1': H('coil', (5.6, -2.6, 25.0), (-.12, .97, .20), (0, .2, -.97), hint=(.35, -1, -.35)),
    'K.stab2': H('through', (.4, 14.6, 27.6), (-.16, .98, .12), (0, .12, -.98), hint=(.8, -.1, -.6)),
    # ---- a heavy thing in both: over the shoulder; across the body, head up; a swing; the slam
    'M.low': H('stand', (4.4, 6.8, 27.8), (.13, -.67, .73), (.97, .10, -.14), grip=-5.4, hint=(.9, -.5, -.6)),
    'M.guard': H('ready', (4.9, 7.6, 28.6), (.36, .10, .93), (-.30, .94, 0), two=-7.6, grip=2.0, hint=(.6, -.7, -.7), hint2=(-.6, -.5, -.7)),
    'M.swing1': H('coil', (6.6, -1.6, 32.4), (.62, -.52, .59), (.50, .82, .20), two=-7.4, grip=1.5, hint=(1, -.6, -.2), hint2=(-.4, .5, -.8)),
    'M.swing2': H('mid', (4.2, 10.6, 28.6), (.62, .76, .20), (-.78, .60, -.15), two=-7.0, grip=.5, hint=(1, -.2, -.5), hint2=(-.8, -.3, -.6)),
    'M.swing3': H('through', (-3.7, 9.8, 24.0), (-.88, .40, -.26), (-.42, -.88, .06), two=-7.0, grip=0, hint=(.8, .2, -.6), hint2=(-.6, -.6, -.6)),
    'M.slam1': H('high', (1.4, -.6, 42.8), (.03, -.78, .63), (0, .63, .78), two=-5.6, grip=0, hint=(1, .3, .2), hint2=(-1, .3, .2)),
    'M.slam2': H('mid', (1.0, 11.4, 37.4), (.0, .62, .785), (0, .785, -.62), two=-5.8, grip=0, hint=(1, .1, -.3), hint2=(-1, .1, -.3)),
    'M.slam3': H('slam', (.9, 16.0, 15.4), (.0, .78, -.625), (0, -.625, -.78), two=-6.4, grip=0, hint=(1, -.1, .3), hint2=(-1, -.1, .3)),
    # ---- a staff with a head: upright by the foot; levelled; a thrust; the sweep, right round
    'X.low': H('stand', (11.0, 8.0, 23.0), (0, .17, .985), (.26, .965, 0), grip=-8.6, hint=(.7, -.6, -.7)),
    'X.guard': H('ready', (5.4, .6, 23.2), (-.32, .76, .565), (.10, .60, -.80), two=10.6, grip=-17.0, hint=(.60, -1, -.22), hint2=(-.7, 0, -.8)),
    'X.thrust1': H('coil', (5.9, -4.4, 26.4), (-.27, .95, .16), (.05, .16, -.98), two=9.4, grip=-17.0, hint=(.4, -1, -.45), hint2=(-.6, .1, -.8)),
    'X.thrust2': H('mid', (5.0, 6.8, 24.2), (-.34, .94, .06), (.05, .14, -.98), two=6.0, grip=-17.0, hint=(.9, -.6, -.1), hint2=(-.8, -.1, -.6)),
    'X.sweep1': H('coil', (9.8, .4, 26.0), (.80, -.54, .25), (.54, .84, .05), two=-8.6, grip=-7.0, hint=(.8, -.6, -.6), hint2=(-.3, .5, -.8)),
    'X.sweep2': H('mid', (4.6, 11.6, 24.2), (.88, .47, -.02), (-.47, .88, 0), two=-7.6, grip=-7.0, hint=(.9, -.2, -.6), hint2=(-.8, -.4, -.6)),
    'X.sweep3': H('mid', (.8, 12.4, 24.6), (-.72, .69, -.02), (-.69, -.72, 0), two=-7.4, grip=-7.0, hint=(.9, -.1, -.6), hint2=(-.8, -.4, -.6)),
    'X.sweep4': H('through', (-5.6, 7.4, 26.0), (-.985, .06, .16), (-.06, -.99, 0), two=-7.4, grip=-7.0, hint=(.7, .3, -.7), hint2=(-.5, -.8, -.4)),
    # ---- claws, never two alike: one low and back; it winds up, rakes across and ends low; or comes over the top and down
    'C.low': H('stand', (7.0, 2.6, 20.0), hint=(.8, -.8, 0)),
    'C.guard': H('ready', (9.4, 2.2, 22.6), hint=(-.1, -1, .1)),
    'C.swipe1': H('coil', (9.6, -3.6, 35.6), hint=(.7, -.2, -.9)),
    'C.swipe2': H('mid', (6.4, 11.6, 31.2), hint=(.9, -.5, -.1)),
    'C.swipe3': H('through', (-3.8, 12.2, 21.0), hint=(.7, -.6, .4)),
    'C.rend1': H('high', (7.6, -1.0, 42.6), hint=(.9, .1, -.5)),
    'C.rend2': H('mid', (5.2, 12.0, 34.4), hint=(.9, -.3, .1)),
    'C.rend3': H('slam', (3.2, 15.2, 16.0), hint=(.9, .1, .6)),
    'D.reach': H('garde', (2.2, 14.8, 30.4), (-.04, 1, .05), (0, .05, -1), hint=(.6, -.1, -.8)),
    # ---- a light, low and held up
    'N.low': H('stand', (7.0, 6.6, 20.4), (0, 0, -1), (1, 0, 0), hint=LOW_R),
    'N.lift': H('stand', (9.8, 10.2, 28.6), (0, 0, -1), (1, 0, 0), hint=(.45, -.3, -1)),                     # held out ahead at the breast's height, the elbow under it: light on the way and none in the eyes
    # ---- a shovel at work, its handle under the right hand: in, pressed down, up with it, and over the left side
    'V.dig0': H('dig0', (2.2, 3.4, 20.2), (4.2, -19.5, 19.6), (1, 0, 0), two=-6.4, grip=-3.1, hint=(.40, -1, -.45), hint2=(-.9, -.2, -.4)),
    'V.dig1': H('dig1', (3.6, .6, 17.7), (4.8, -24.7, 12.4), (1, 0, 0), two=-7.0, grip=-3.1, hint=(.45, -1, -.25), hint2=(-.9, -.1, -.4)),
    'V.dig2': H('dig2', (3.8, .4, 20.6), (8.2, -25.6, 5.6), (1, 0, 0), two=-7.1, grip=-3.1, hint=(.45, -1, -.35), hint2=(-.8, -.2, -.6)),
    'V.dig3': H('dig3', (1.8, 6.4, 22.6), (.93, -.345, -.125), (.25, .82, -.38), two=-8.0, grip=-3.1, hint=(.8, -.1, -.7), hint2=(-.5, -.6, -.8)),
    'Y.over': H('stand', (4.7, 5.5, 31.0), hint=(.55, .05, -1)),                                      # closed on the neck of a sack that hangs over the shoulder
}
# the left hand's own, when it is not the second on a thing
LEFTS = {
    'low': H('stand', (-6.0, 2.9, 19.5), (-.02, .46, -.89), (0, .89, .46), side=-1, hint=LOW_L),
    'aim': H('ready', (-2.7, 15.0, 32.4), (.02, 1, .02), (-.06, 0, 1), side=-1, hint=(-.7, -.1, -.8)),
    'kick': H('ready', (-2.8, 14.0, 33.8), (.0, .92, .39), (-.06, -.39, .92), side=-1, hint=(-.7, -.1, -.8)),
    'N.low': H('stand', (-7.0, 6.6, 20.4), (0, 0, -1), (-1, 0, 0), side=-1, hint=LOW_L),
    'N.lift': H('stand', (-9.8, 10.2, 28.6), (0, 0, -1), (-1, 0, 0), side=-1, hint=(-.45, -.3, -1)),
    # a shield, by how the body stands: carried; before them; put forward as they wind up; held up under a high blow; swung open to let the blow by; out behind it; low beside a slam
    'shield': wall('stand', (-4.4, 3.6, 22.2), (-.52, .855), (-.9, -.7, 0)),
    'sguard': wall('ready', (-3.3, 9.0, 25.8), (-.30, .95), (-.9, -.2, -.7), .06),
    'scoil': wall('coil', (-2.7, 10.4, 26.6), (-.16, .98), (-.9, -.1, -.7), .06),
    'shigh': wall('high', (-3.7, 8.4, 27.2), (-.26, .96), (-.9, -.1, -.7), .10),
    'smid': wall('mid', (-6.8, 8.0, 25.4), (-.62, .78), (-.8, -.5, -.6), .05),
    'sback': wall('through', (-9.4, 3.0, 25.0), (-.93, .36), (-.5, -.9, -.5), .05),
    'sslam': wall('slam', (-8.8, 7.6, 20.4), (-.84, .54), (-.6, -.7, -.3), .05),
    # the other claw's: forward and high while the right is low; drawn in, then up behind, as the right rakes; low, then up through the front, as the right comes down
    'C.lead': H('ready', (-8.2, 8.0, 29.4), side=-1, hint=(.2, -.5, -1)),
    'C.wait': H('coil', (-6.4, 9.2, 28.6), side=-1, hint=(.2, -.6, -1)),
    'C.draw': H('mid', (-9.2, .6, 25.4), side=-1, hint=(-.5, -1, -.1)),
    'C.up': H('through', (-9.6, -2.6, 33.0), side=-1, hint=(-.7, -.5, -.9)),
    'C.under': H('high', (-8.6, -2.6, 20.8), side=-1, hint=(-.6, -1, .1)),
    'C.rise': H('mid', (-7.2, 8.6, 21.8), side=-1, hint=(-.8, -.8, .2)),
    'C.risen': H('slam', (-8.4, 9.0, 31.6), side=-1, hint=(-.8, -.4, -.8)),
    # empty: a fist kept before the belly; out ahead; swung back; up behind, as a fencer's; thrown back in a lunge
    'rest': H('ready', (-3.9, 8.4, 25.6), side=-1, hint=(-.45, -.55, -.95)),
    'fore': H('coil', (-4.4, 11.2, 28.6), side=-1, hint=(-.5, -.2, -1)),
    'aft': H('through', (-8.0, -8.8, 23.0), side=-1, hint=(-.5, -.3, -.9)),
    'back': H('garde', (-6.4, -8.6, 36.8), side=-1, hint=(-.6, -.8, -.2)),
    'hip': H('garde', (-5.2, -3.0, 21.4), side=-1, hint=(-.8, -.7, -.3)),              # on the belt, as someone fires one-handed
    'trail': H('lunge', (-6.6, -8.2, 31.4), side=-1, hint=(-.5, -.6, -.7)),
}
h_ = HOLDS['C.low']                                                    # by the other thigh, the same mirrored
LEFTS['C.low'] = H(h_.stance, (-h_.at[0],) + tuple(h_.at[1:]), side=-1, hint=(-h_.hint[0],) + tuple(h_.hint[1:]))
# ---- in plate a hold that would go through a shoulder pad has one of its own, the nearest that stands clear (`padfit.py`), named with a ^
CLEAR = json.loads((pathlib.Path(__file__).parent / 'clear.json').read_text())                # what the fitter found: {'plate' or 'giant': {hold: [at, along, up]}}


def moved(h, at=None, a=None, b=None, **k):
    """The hold elsewhere."""
    n = copy.copy(h)
    n.at = tuple(at or n.at)
    if a:
        n.a = unit(a)
        n.b = b or n.b
        n.b = unit(minus(n.b, times(n.a, inner(n.b, n.a))))
    n.__dict__.update(k)
    return n


OUT_OF_PADS = {'M.low': dict(at=(4.4, 6.8, 27.8), a=(.13, -.67, .73)), 'M.guard': dict(at=(6.4, 7.8, 27.4), a=(.62, .04, .78)), 'M.swing1': {}, 'M.swing2': {}, 'Q.guard': {}, 'D.guard': {}, 'D.draw': {}, 'X.thrust1': {}}
if BODY != 'giant':
    for n_, (at_, hint_) in CLEAR.get('claw', {}).items():                   # a claw is as wide as a shoulder pad: where it and its forearm stand clear of one, for everybody alike
        d_, n_ = (LEFTS, n_[5:]) if n_.startswith('left:') else (HOLDS, n_)
        d_[n_] = moved(d_[n_], at_, hint=tuple(hint_))
    for n_, k_ in OUT_OF_PADS.items():
        got_ = CLEAR.get('plate', {}).get(n_)
        HOLDS[n_ + '^'] = moved(HOLDS[n_], *got_) if got_ else moved(HOLDS[n_], **k_)
else:
    # ---- the champion's: as far out as their shoulders are; a long gun from the hip; what is heavy hangs at the side, its head by the ground
    for d_ in (HOLDS, LEFTS):
        for n_, h_ in list(d_.items()):
            x_, y_, z_ = h_.at
            d_[n_] = moved(h_, (x_ + FAR * (1.0 if h_.two is None else .55) * max(-1.0, min(1.0, x_ / 4.0)), y_ + .5 * (y_ > 4), z_))
    HOLDS['M.low'] = moved(HOLDS['S.low'], (8.7, 3.4, 20.4), (.07, .60, -.80), (0, .80, .60), grip=-4.6)
    HOLDS['M.guard'] = moved(HOLDS['M.guard'], (8.4, 8.4, 27.0), (.60, .06, .79))
    HOLDS['X.thrust2'] = moved(HOLDS['X.thrust2'], (6.0, 7.4, 24.2), (-.24, .96, .12))
    for n_, v_ in CLEAR.get('giant', {}).items():
        d_, n_ = (LEFTS, n_[5:]) if n_.startswith('left:') else (HOLDS, n_)
        d_[n_] = moved(d_[n_], *v_)
    for n_ in ('low', 'aim', 'kick'):
        HOLDS['L.' + n_] = HOLDS['H.' + n_]
    HOLDS['L.rack'] = moved(HOLDS['H.aim'], two=HOLDS['H.aim'].two - 1.6)
for n_, h_ in list(HOLDS.items()):                                        # a weapon of ordinary size in both the champion's hands: the hands as far apart as it is long
    if h_.two is not None and '^' not in n_:
        HOLDS[n_ + '-'] = moved(h_, two=h_.two / SCALE)
HOLDS['X.low-'] = moved(HOLDS['X.low'], (12.0, 7.4, 21.8), grip=-.6)                          # and a staff that stands on its foot, held higher up
TWO = tuple(n for n, h in HOLDS.items() if h.two is not None)              # both hands on it

# ---- the clips a body is drawn in, and which stance is which frame of `fight`
FIGHT = ('ready', 'ready+', 'garde', 'garde+', 'coil', 'mid', 'through', 'high', 'slam', 'lunge')
WESTWARD = tuple(n + '~' for n in ('ready', 'ready+', 'coil', 'mid', 'through', 'high', 'slam'))       # the other way about, for a shield-bearer seen from the west
MIRRORED = ('se', 'e', 'ne')                                              # what those are drawn in, then turned over


def stance(n):
    k = dict(STANCE[n.rstrip('+~')])
    if n.endswith('~'):
        k = flipped(k)
    if '+' in n:                                                  # the breath of someone waiting
        k['lift'] = .67
    return Pose(**k)


FIGHT += WESTWARD
CLIPS['fight'] = Clip(520, [stance(n) for n in FIGHT])
LOAD = Pose(**{**STANCE['stand'], 'hands': {s: ((s * 4.3, 7.4, 23.6), (.75 * s, -.5, -.65), (-.75 * s, .35, .65)) for s in SIDES}})


# ---- what the arms do in a clip where its body's poses do not say, as most of these have another's body: how long each frame shows, and whether they go
# round; then of each frame whose body it is, where the right fist is and which way its elbow points, and the left's
DOES = {
    'reach': ((130, 110, 300), False, (                                     # one hand at the breast's height: the right, or the left of someone whose right is full
        (('idle', 0), (4.9, 7.0, 24.6), (.7, -.7, -.7), (-4.9, 7.0, 24.6), (-.7, -.7, -.7)),
        (('reach', 0), (4.0, 10.8, 27.0), (.8, -.3, -.9), (-3.9, 10.4, 27.0), (-.8, -.3, -.9)),
        (('reach', 0), (2.9, 14.8, 29.2), (.8, -.2, -.9), (-3.2, 13.2, 29.0), (-.8, -.2, -.9)))),
    'throw': ((210, 70, 280), False, (                                      # up over the head in both, and let go
        (('fight', 'coil'), (6.2, -2.4, 39.6), (1, .1, -.4), (.2, 3.0, 41.2), (-.9, .5, -.3)),
        (('fight', 'mid'), (3.2, 11.4, 39.8), (1, .1, -.5), (-4.6, 9.4, 34.4), (-.8, 0, -.8)),
        (('fight', 'through'), (-2.4, 13.4, 23.0), (.8, .3, -.3), (-7.6, .6, 21.8), (-.6, -.8, -.4)))),
    'eat': ((520, 160, 480), True, (                                        # from the board to the mouth, the other hand about the bowl
        (('sit', 0), (3.4, 8.6, 20.4), (.9, -.4, -.5), (-2.6, 7.6, 21.0), (-.9, -.3, -.6)),
        (('sit', 0), (2.8, 7.6, 26.0), (1, -.1, -.5), (-2.6, 7.5, 21.5), (-.9, -.3, -.6)),
        (('sit', 1), (.5, 4.4, 32.5), (1, .1, -.5), (-2.6, 7.3, 22.2), (-.9, -.3, -.6)))),
    'talk': ((480, 360, 480), True, (                                       # a hand that speaks; the other at the belt, then it joins in
        (('idle', 0), (6.0, 7.6, 25.4), (.5, -.7, -.8), (-2.9, 3.75, 23.3), (-1.0, -.55, -.15)),
        (('idle', 1), (8.8, 5.8, 31.0), (.4, -.5, -1), (-4.8, 6.2, 24.2), (-.7, -.7, -.6)),
        (('idle', 2), (6.6, 9.0, 27.6), (.6, -.5, -.9), (-7.2, 7.6, 26.8), (-.6, -.6, -.8)))),
    'haul': (CLIPS['haul'].ms, True, (                                      # a rope before them: one hand takes it high as the other lets go low
        (('haul', 0), (.8, 5.8, 41.4), (1, .3, -.3), (-.9, 7.0, 25.0), (-1, -.3, -.3)),
        (('haul', 1), (.9, 7.2, 28.6), (1, -.1, -.5), (-1.7, 8.2, 31.6), (-1, .1, -.5)),
        (('haul', 2), (.9, 7.0, 25.0), (1, -.3, -.3), (-.8, 5.8, 41.4), (-1, .3, -.3)),
        (('haul', 3), (1.7, 8.2, 31.6), (1, .1, -.5), (-.9, 7.2, 28.6), (-1, -.1, -.5)))),
}
AS_EMPTY = ('walk', 'run', 'talk', 'hurt', 'fall') + LOW                   # both hands empty: they go with each body's own shoulders, and its own trunk hides them
BY_POSE = ('walk', 'work', *LOW, 'run', 'stoop', 'hurt', 'fall')           # whose bodies' poses say what the arms do


def shows(move):
    """A clip frame by frame: whose body each shows, `(clip, frame)`."""
    if move in DOES:
        return [(c, FIGHT.index(n) if c == 'fight' else n) for (c, n), *_ in DOES[move][2]]
    return [(move, k) for k in range(len(CLIPS[move].poses))]


def lasts(move):
    """How long each frame of a clip shows, ms, and whether it goes round."""
    ms, loop = DOES[move][:2] if move in DOES else (CLIPS[move].ms, CLIPS[move].loop)
    return list(ms) if isinstance(ms, tuple) else [ms] * len(shows(move)), loop


def does(move, k):
    """The pose of the arms in a frame of one of `DOES`."""
    clip, n = shows(move)[k]
    _, r, e, l, f = DOES[move][2][k]
    return Pose(**{**vars(CLIPS[clip].poses[n]), 'hands': {1: (r, e), -1: (l, f)}, 'free': move in AS_EMPTY})


def arm_poses(s):
    """Every pose the arm on side `s` is drawn in: name -> (pose, the point it hangs on)."""
    own = 'rsh' if s == 1 else 'lsh'
    out = {'idle': (CLIPS['idle'].poses[0], own)}
    for c in BY_POSE:
        out.update({f'{c}{k}': (p, own) for k, p in enumerate(CLIPS[c].poses)})
    for c in DOES:
        out.update({f'{c}{k}': (does(c, k), own) for k in range(len(shows(c)))})
    for n, h in HOLDS.items():
        if h.two is not None:
            out[n] = (h.pose(), 'neck')
        elif s == 1:
            out[n] = (h.pose(), own)
    if s == -1:
        out.update({n: (h.pose(), own) for n, h in LEFTS.items() if not n.endswith('~')})
    out.update({n: (h.pose(), own) for n, h in OTHER[s].items()})
    out['load'] = (LOAD, 'neck')
    return out


# ---- what each thing is, by how it is held
KIND = {'slugger': 'P', 'revolver': 'P', 'beampistol': 'P', 'longgun': 'L', 'beamgun': 'L', 'plasma': 'L', 'gun': 'L', 'arc': 'H', 'sword': 'S', 'sawsword': 'S', 'sawaxe': 'S', 'duel': 'D', 'knife': 'K',
        'maul': 'M', 'storm': 'M', 'halberd': 'X', 'crozier': 'X', 'claw': 'C', 'mace': 'W', 'lantern': 'N', 'shovel': 'V', 'hammer': 'T', 'crate': 'B', 'sack': 'B', 'cell': 'B', 'shield': 'Q', 'slung': 'Y'}
KIND.update({XL + t: k for t, k in KIND.items() if k not in 'TBVNY'})
GUN_KINDS, BLADE_KINDS = ('P', 'L', 'H'), ('S', 'W', 'D', 'K', 'M', 'X', 'C')
# A step of an action: which stance the body is in, what the right arm does, what a free left arm does, how long (ms), and what is
# seen beside it. A left arm with something of its own does that thing's part instead (`OFF`).
ACTS = {
    'P': dict(held='P.low', ready=('garde', 'P.aim', 'hip'), shot=[('garde', 'P.aim', 'hip', 420, ''), ('garde', 'P.kick', 'hip', 70, 'flash'), ('garde', 'P.kick', 'hip', 70, ''), ('garde', 'P.aim', 'hip', 420, '')]),
    'P2': dict(held='P.low', ready=('ready', 'P.aim2', ''), shot=[('ready', 'P.aim2', '', 420, ''), ('ready', 'P.kick2', '', 70, 'flash'), ('ready', 'P.kick2', '', 90, ''), ('ready', 'P.aim2', '', 420, '')]),
    'L': dict(held='L.low', ready=('ready', 'L.aim', ''), shot=[('ready', 'L.aim', '', 520, ''), ('ready', 'L.kick', '', 70, 'flash'), ('ready', 'L.kick', '', 90, ''), ('ready', 'L.aim', '', 520, '')]),
    'L2': dict(held='L.low', ready=('ready', 'L.aim', ''), shot=[('ready', 'L.aim', '', 420, ''), ('ready', 'L.kick', '', 70, 'flash'), ('ready', 'L.kick', '', 130, ''), ('ready', 'L.aim', '', 120, ''), ('ready', 'L.rack', '', 210, ''), ('ready', 'L.aim', '', 420, '')]),
    'H': dict(held='H.low', ready=('ready', 'H.aim', ''), shot=[('ready', 'H.aim', '', 420, '')] + [('ready', h, '', 80, 'flash') for h in ('H.kick', 'H.aim', 'H.kick', 'H.aim', 'H.kick')] + [('ready', 'H.aim', '', 520, '')]),
    'S': dict(held='S.low', ready=('ready', 'S.guard', 'rest'),
              light=[('ready', 'S.guard', 'rest', 260, ''), ('coil', 'S.cut1', 'fore', 170, ''), ('mid', 'S.cut2', 'rest', 60, 'cut1'), ('through', 'S.cut3', 'aft', 80, 'cut2'), ('through', 'S.cut3', 'aft', 170, ''), ('ready', 'S.guard', 'rest', 420, '')],
              heavy=[('ready', 'S.guard', 'rest', 260, ''), ('high', 'S.hew1', 'fore', 340, ''), ('mid', 'S.hew2', 'rest', 60, 'hew1'), ('slam', 'S.hew3', 'aft', 90, 'hew2'), ('slam', 'S.hew3', 'aft', 280, ''), ('ready', 'S.guard', 'rest', 460, '')]),
    'D': dict(held='S.low', ready=('garde', 'D.guard', 'back'),
              light=[('garde', 'D.guard', 'back', 320, ''), ('garde', 'D.draw', 'back', 110, ''), ('garde', 'D.reach', 'back', 130, 'jab'), ('garde', 'D.guard', 'back', 420, '')],
              heavy=[('garde', 'D.guard', 'back', 300, ''), ('garde', 'D.draw', 'back', 280, ''), ('lunge', 'D.lunge', 'trail', 90, 'thrust'), ('lunge', 'D.lunge', 'trail', 300, ''), ('garde', 'D.guard', 'back', 480, '')]),
    'K': dict(held='S.low', ready=('ready', 'K.guard', 'rest'),
              light=[('ready', 'K.guard', 'rest', 240, ''), ('coil', 'S.cut1', 'fore', 90, ''), ('mid', 'S.cut2', 'rest', 50, 'nick1'), ('through', 'S.cut3', 'aft', 70, 'nick2'), ('through', 'S.cut3', 'aft', 60, ''), ('ready', 'K.guard', 'rest', 380, '')],
              heavy=[('ready', 'K.guard', 'rest', 240, ''), ('coil', 'K.stab1', 'fore', 240, ''), ('through', 'K.stab2', 'aft', 80, 'stab'), ('through', 'K.stab2', 'aft', 210, ''), ('ready', 'K.guard', 'rest', 420, '')]),
    'M': dict(held='M.low', ready=('ready', 'M.guard', ''),
              light=[('ready', 'M.guard', '', 280, ''), ('coil', 'M.swing1', '', 240, ''), ('mid', 'M.swing2', '', 70, 'swing1'), ('through', 'M.swing3', '', 90, 'swing2'), ('through', 'M.swing3', '', 230, ''), ('ready', 'M.guard', '', 460, '')],
              heavy=[('ready', 'M.guard', '', 280, ''), ('high', 'M.slam1', '', 460, ''), ('mid', 'M.slam2', '', 70, 'slam1'), ('slam', 'M.slam3', '', 80, 'slam2 hit1'), ('slam', 'M.slam3', '', 90, 'shock1 hit2 slam2.'), ('slam', 'M.slam3', '', 110, 'shock2 hit3'), ('slam', 'M.slam3', '', 90, 'shock3'), ('slam', 'M.slam3', '', 80, 'shock3 hit4'), ('slam', 'M.slam3', '', 70, 'shock3'), ('ready', 'M.guard', '', 520, '')]),
    'X': dict(held='X.low', ready=('ready', 'X.guard', ''),
              light=[('ready', 'X.guard', '', 280, ''), ('coil', 'X.thrust1', '', 190, ''), ('mid', 'X.thrust2', '', 90, 'poke'), ('mid', 'X.thrust2', '', 170, ''), ('ready', 'X.guard', '', 440, '')],
              heavy=[('ready', 'X.guard', '', 260, ''), ('coil', 'X.sweep1', '', 380, ''), ('mid', 'X.sweep2', '', 70, 'sweep1'), ('mid', 'X.sweep3', '', 70, 'sweep2'), ('through', 'X.sweep4', '', 100, 'sweep3'), ('through', 'X.sweep4', '', 270, ''), ('ready', 'X.guard', '', 500, '')]),
    'C': dict(held='C.low', ready=('ready', 'C.guard', 'rest'),
              light=[('ready', 'C.guard', 'rest', 240, ''), ('coil', 'C.swipe1', 'fore', 150, ''), ('mid', 'C.swipe2', 'rest', 60, 'swipe1'), ('through', 'C.swipe3', 'aft', 80, 'swipe2'), ('through', 'C.swipe3', 'aft', 130, ''), ('ready', 'C.guard', 'rest', 380, '')],
              heavy=[('ready', 'C.guard', 'rest', 240, ''), ('high', 'C.rend1', 'fore', 330, ''), ('mid', 'C.rend2', 'rest', 60, 'rend1'), ('slam', 'C.rend3', 'aft', 90, 'rend2'), ('slam', 'C.rend3', 'aft', 270, ''), ('ready', 'C.guard', 'rest', 440, '')]),
    'N': dict(held='N.low', ready=('', 'N.lift', '')),
    'V': dict(held='X.low', ready=('ready', 'X.guard', '')),
    'T': dict(held='P.low', strike=[('coil', 'S.cut1', 'fore', 190, ''), ('mid', 'S.cut2', 'rest', 60, ''), ('through', 'S.cut3', 'aft', 190, ''), ('mid', 'S.cut2', 'rest', 140, '')]),      # a tool comes down as a mace does, and goes up again
    'B': dict(held='load'),
    'Y': dict(held='Y.over'),                                                # a sack as people carry one: over the shoulder, the other hand free
}
ACTS['W'] = {v: [(*st[:4], st[4].replace('cut', 'bash').replace('hew', 'club')) for st in x] if isinstance(x, list) else x for v, x in ACTS['S'].items()}      # a mace: the blade's own holds, a heavier path
for a_ in ACTS.values():                                               # a path through the air fades for a moment while its weapon is held where it ended
    for v_ in ('light', 'heavy'):
        out_ = []
        for i_, st_ in enumerate(a_.get(v_, ())):
            was = a_[v_][i_ - 1] if i_ else None
            if was and was[4] and not st_[4] and st_[:3] == was[:3] and 'shock' not in was[4]:
                out_ += [(*st_[:3], 60, was[4].split()[0] + '.')] + ([(*st_[:3], st_[3] - 60, '')] if st_[3] > 60 else [])
            else:
                out_.append(st_)
        if out_:
            a_[v_] = out_
# the left hand's own thing: how it is held, how it is readied, and what it does while the right strikes
OFF = {'P': dict(held='low', ready='aim', kick='kick'), 'N': dict(held='N.low', ready='N.lift'), 'Q': dict(held='shield', ready='sguard'),
       'C': dict(held='C.low', ready='C.lead', by={'C.guard': 'C.lead', 'C.swipe1': 'C.wait', 'C.swipe2': 'C.draw', 'C.swipe3': 'C.up', 'C.rend1': 'C.under', 'C.rend2': 'C.rise', 'C.rend3': 'C.risen'})}
# with a shield on the arm: it goes as the body does, a blade's guard is over the shoulder, a pistol's bearer stands square, a thin blade cuts as a broad one
WALL = {'ready': 'sguard', 'garde': 'sguard', 'coil': 'scoil', 'high': 'shigh', 'mid': 'smid', 'through': 'sback', 'slam': 'sslam', 'lunge': 'sback'}
BEHIND = {'S.guard': 'Q.guard'}
AS_BROAD = {'D': 'S'}
# which pictures of a thing are drawn: the holds of its kind, and more for some
HELD_IN = {k: tuple(dict.fromkeys([a['held']] + ([a['ready'][1]] if 'ready' in a else []) + [st[1] for v in ('light', 'heavy', 'shot', 'strike') for st in a.get(v, ())])) for k, a in ACTS.items()}
LEFT_IN = {'P': ('low', 'aim', 'kick'), 'C': ('C.low',) + tuple(OFF['C']['by'].values()), 'N': ('N.low', 'N.lift'), 'Q': ('shield',) + tuple(dict.fromkeys(WALL.values()))}
SHIELDED = 'SWDKPCNT'                                                    # the kinds someone with a shield may have in the other hand


def with_shield(thing):
    """The holds a thing is in when a shield is on the other arm."""
    k = KIND[thing]
    return tuple(dict.fromkeys(BEHIND.get(n, n) for n in HELD_IN[AS_BROAD.get(k, k)])) if k in SHIELDED else ()


def holds_of(thing):
    """Every hold a thing is ever in, of either size."""
    k, made = KIND[thing], thing.removeprefix(XL)
    own = HELD_IN['P'] + HELD_IN['P2'][1:] if made == 'slugger' else HELD_IN['L2' if made == 'gun' else k]
    return tuple(dict.fromkeys(own + with_shield(thing)))


def turned_over(h, face=1):
    """A hold the other way about. `face` -1: a shield's, whose outer side stays its outer side."""
    neg = lambda v: None if v is None else (-v[0],) + tuple(v[1:])
    m = Hold('stand', neg(h.at), side=-h.side, hint=neg(h.hint), grip=h.grip)
    m.stance, m.a = h.stance + '~', times(neg(h.a), face) if h.a else None                # a claw lies as its forearm does
    if h.a:
        m.b = neg(h.b)
    return m


for n_ in list(STANCE):
    STANCE[n_ + '~'] = flipped(STANCE[n_])
OTHER = {1: {n + '~': turned_over(LEFTS[n], -1) for n in LEFT_IN['Q']}, -1: {n + '~': turned_over(HOLDS[n]) for m in dict.fromkeys(x for t in KIND for x in with_shield(t)) for n in (m, m + '^') if n in HOLDS}}
HOLDS.update(OTHER[1])
LEFTS.update(OTHER[-1])
for n_ in ('Q.guard~', 'Q.guard^~'):                                      # seen from the west the blade behind a shield would stand on the helm: farther ahead, and upright
    if n_ in LEFTS:
        x_, y_, z_ = LEFTS[n_].at
        LEFTS[n_] = moved(LEFTS[n_], *(((-10.0, 7.1, 34.8), (-.14, .13, .98)) if BODY != 'giant' else ((x_, y_ + 4.5, z_), (-.16, .15, .97))))


def check():
    """How far past a limb's length any hold asks a hand or a foot to go."""
    bad = []
    for d, hs in (('', HOLDS), ('left ', LEFTS)):
        for n, h in hs.items():
            b = Bones(h.pose(), 's')
            if b.short > .05:
                bad.append(f'{d}{n} {b.short:.2f}')
    return bad


if __name__ == '__main__':
    print('stances', {n: round(Bones(Pose(**k), 's').short, 2) for n, k in STANCE.items()})
    print('short:', ', '.join(check()) or 'none')
    b_ = {n: Bones(Pose(**STANCE[n]), 's') for n in STANCES}
    print('shoulders', {n: tuple(tuple(round(v, 1) for v in b.own_at('chest', SHOULDER[q])) for q in SIDES) for n, b in b_.items()})
    for n in LEFT_IN['Q']:                                               # the arm is behind the plate all the way
        h = LEFTS[n]
        b = Bones(h.pose(), 's')
        out_ = cross(h.a, h.b)
        behind = lambda p: round(1.45 - inner(minus(p, h.at), out_), 1)
        print(f"{n:8s} elbow {tuple(round(v, 1) for v in b.own_at('fore-1', ELBOW[-1]))} is {behind(b.own_at('fore-1', ELBOW[-1]))} behind the plate, the shoulder {behind(b.own_at('chest', SHOULDER[-1]))}")
