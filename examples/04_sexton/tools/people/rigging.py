"""A person's skeleton: the joints at rest, a pose as a few numbers, and each
bone's move from rest to where the pose puts it.

Units are the toolkit's: one a px of rise, 1.2247 a px of ground; u to their
right, v ahead, z up. BODY names the body this process draws, a row of
`bodies.py` over the lean man's joints.
"""
import exact
import math
import os

import numpy as np

import bodies
from rigid import *
from toolkit import rig, sdf, trace
from toolkit.vec import cross, inner, minus, mix, plus, size, times, unit

G = sdf.GROUND
X, Y, Z = (1., 0., 0.), (0., 1., 0.), (0., 0., 1.)
SIDES = (1, -1)                      # 1 is their right


# the joints at rest; `s` is the side
HIP = {s: (2.05 * s, 0.0, 20.6) for s in SIDES}
KNEE = {s: (2.25 * s, 0.55, 11.3) for s in SIDES}
ANKLE = {s: (2.35 * s, -0.4, 1.95) for s in SIDES}
SHOULDER = {s: (4.25 * s, -0.5, 31.8) for s in SIDES}
ELBOW = {s: (5.45 * s, -0.8, 25.7) for s in SIDES}
WRIST = {s: (5.45 * s, 0.75, 20.0) for s in SIDES}
PELVIS, WAIST, NECK, HEAD = (0.0, 0.0, 20.6), (0.0, 0.0, 23.0), (0.0, -0.4, 34.0), (0.0, 0.7, 38.3)
# ---- the body this process draws: a row of numbers over the skeleton (`bodies.py`). Every joint, size and place a piece names is
# the lean man's; `widen` takes one to where this body has it and `narrow` brings it back, so a piece is written once
BODY = os.environ.get('BODY', 'man_lean')
BUILD = bodies.BODIES[BODY]
LEAN = BODY == 'man_lean'
PAUNCH = BUILD.get('paunch')
HEMK, FOLDK, HEADK, STOOP, BUST, WIDE, SCALE = (BUILD.get(k, d) for k, d in (('hem', 1.0), ('fold', 1.0), ('head', 1.0), ('stoop', 0.0), ('bust', None), ('wide', 1.0), ('scale', 1.0)))
BELLY, APART = BUILD.get('belly', 0.0), BUILD.get('apart', 0.0)
ARMK, LEGK = BUILD.get('arm', (1.0,) * 3), BUILD.get('leg', (1.0,) * 3)            # at the shoulder, the elbow, the wrist; the hip, the knee, the ankle
THIGH, SHIN = size(minus(KNEE[1], HIP[1])), size(minus(ANKLE[1], KNEE[1]))
UPPER, FORE = size(minus(ELBOW[1], SHOULDER[1])), size(minus(WRIST[1], ELBOW[1]))
LEGS = BUILD.get('legs', 1.0)                             # how long its legs are, of the lean man's: how tall it stands, head and trunk alike
DOWN_ = (THIGH + SHIN) * (1 - LEGS)                       # so much lower the hips are, and all above them
SOLE = {s: (2.5 * s, 0.9, 0.05) for s in SIDES}          # the print's middle, its heel and its toe
HEEL = {s: (2.5 * s, -1.6, 0.05) for s in SIDES}
TOE = {s: (2.5 * s, 3.4, 0.05) for s in SIDES}


def girth(z):
    return exact.interp(z, bodies.Z, BUILD['x']), exact.interp(z, bodies.Z, BUILD['y'])


def _shoulder(s):
    kx, ky = girth(SHOULDER[s][2])
    return (SHOULDER[s][0] * float(kx), SHOULDER[s][1] * float(ky), SHOULDER[s][2])


# this body's own joints: what `Bones` solves with
OWN = dict(shoulder=SHOULDER, elbow=ELBOW, wrist=WRIST, hip=HIP, knee=KNEE, ankle=ANKLE)
if not LEAN:
    sh_ = {s: _shoulder(s) for s in SIDES}
    OWN = dict(shoulder=sh_, elbow={s: plus(sh_[s], minus(ELBOW[s], SHOULDER[s])) for s in SIDES}, wrist={s: plus(sh_[s], minus(WRIST[s], SHOULDER[s])) for s in SIDES},
               **{k: {s: (p[s][0] * WIDE, *p[s][1:]) for s in SIDES} for k, p in (('hip', HIP), ('knee', KNEE), ('ankle', ANKLE))})
AT_FOOT = OWN['ankle']                                    # the ankle as the foot has it; as the shin has it a shorter leg ends higher, before a pose brings both together
if LEGS != 1:
    k_ = {s: plus(OWN['hip'][s], times(minus(OWN['knee'][s], OWN['hip'][s]), LEGS)) for s in SIDES}
    OWN['ankle'] = {s: plus(k_[s], times(minus(OWN['ankle'][s], OWN['knee'][s]), LEGS)) for s in SIDES}
    OWN['knee'] = k_
FAR = OWN['shoulder'][1][0] - SHOULDER[1][0]              # how much farther out than his its shoulders are
LIMBS_ = {}                                               # a limb's bone: its two ends on the lean man, on this body, and its girth at each
for s_ in SIDES:
    for n_, a_, b_, k_ in (('up', 'shoulder', 'elbow', ARMK[:2]), ('fore', 'elbow', 'wrist', ARMK[1:]), ('thigh', 'hip', 'knee', LEGK[:2]), ('shin', 'knee', 'ankle', LEGK[1:])):
        lean_ = dict(shoulder=SHOULDER, elbow=ELBOW, wrist=WRIST, hip=HIP, knee=KNEE, ankle=ANKLE)
        LIMBS_[f'{n_}{s_}'] = tuple(np.array(v, float) for v in (lean_[a_][s_], lean_[b_][s_], OWN[a_][s_], OWN[b_][s_])) + (k_,)
FOOTK = 1 + (LEGK[2] - 1) * .8


def _limb(bone, v, back):
    A, B, A1, B1, k = LIMBS_[bone]
    if back:
        A, B, A1, B1 = A1, B1, A, B
    ax = B - A
    t = (exact.by(v - A, ax)) / (exact.by(ax, ax))
    r = v - A - t[..., None] * ax
    g = k[0] + (k[1] - k[0]) * np.minimum(np.maximum(t, 0), 1)
    return A1 + t[..., None] * (B1 - A1) + r * (1 / g if back else g)[..., None]


def widen(bone, v):
    """A rest point as every piece names it, on the lean man, to where this body has it."""
    if LEAN:
        return v
    v = np.asarray(v, float)
    if bone in ('chest', 'hips'):
        kx, ky = girth(v[..., 2])
        return np.stack([v[..., 0] * kx, v[..., 1] * ky, v[..., 2]], -1)
    if bone == 'head':
        c = np.array(NECK)
        return c + (v - c) * HEADK
    if bone in LIMBS_:
        return _limb(bone, v, False)
    s = 1 if v.reshape(-1, 3)[0, 0] >= 0 else -1               # a foot
    return np.stack([2.45 * s * WIDE + (v[..., 0] - 2.45 * s) * FOOTK, v[..., 1] * FOOTK, v[..., 2]], -1)


def narrow(bone, v):
    """The way back: a point of this body to the lean man's."""
    if LEAN:
        return v
    if bone in ('chest', 'hips'):
        kx, ky = girth(v[..., 2])
        return np.stack([v[..., 0] / kx, v[..., 1] / ky, v[..., 2]], -1)
    if bone == 'head':
        c = np.array(NECK)
        return c + (v - c) / HEADK
    if bone in LIMBS_:
        return _limb(bone, v, True)
    s = -1 if bone.endswith('-1') else 1
    return np.stack([2.45 * s + (v[..., 0] - 2.45 * s * WIDE) / FOOTK, v[..., 1] / FOOTK, v[..., 2]], -1)


# a distance measured on the lean man is at least this much of the true one, and a bound at most so many times as large
KTRUNK = 1.0 if LEAN else min(1.0, min(BUILD['x']), min(BUILD['y'])) * .86
KMIN = {b: k for b, k in [('chest', KTRUNK), ('hips', KTRUNK), ('head', min(1.0, HEADK))] + [(n, min(1.0, *v[4])) for n, v in LIMBS_.items()]}
KFREE = min(KMIN.values())
KMAX = max(1.0, max(BUILD['x']), max(BUILD['y']), HEADK, *ARMK, *LEGK)
FIST = 1.35                                               # the fist's middle past the wrist
XL = 'xl_'                                                # a weapon made to the champion's own size: `xl_maul`, the same model


class Pose:
    """`hip` moves the hips (right, ahead, up); `lean` tips the whole trunk
    ahead, `bend` the chest over the waist, `yaw` and `roll` turn the chest,
    `nod` and `turn` the head; `lift` is a breath. `feet`: a side to (pivot at
    rest, where it stands, pitch, toe up). `hands`: a side to (where the
    fist's middle goes, which way the elbow points), None hanging. `knees`:
    which way each points."""

    def __init__(self, **k):
        self.hip, self.lean, self.bend, self.yaw, self.roll = (0.0, 0.0, 0.0), 0.0, 0.0, 0.0, 0.0
        self.hipyaw = 0.0
        self.nod, self.turn, self.lift = 0.0, 0.0, 0.0
        self.feet, self.hands, self.knees = {}, {}, {}
        self.wind = (0.0, 0.0)           # how far the cloth's hem trails (right, ahead)
        self.free = False                # both hands empty: they go with the shoulders
        self.laid = False                # sat or lying: as high as what is under them, however long their legs
        self.stride = None               # how much of a stride shorter legs keep: all but a little of a walk's, that no foot slides
        self.__dict__.update(k)


SHARED = not LEAN and BODY != 'giant'                      # its forearms, its hands and what they hold are the lean man's pictures


def lean_elbow(chest, s, at, hint):
    """Where the lean man's elbow is in a hold, his chest as this one's is."""
    sh = chest(SHOULDER[s])
    wr = at
    for _ in range(6):
        el = rig.knee(sh, wr, hint, (UPPER, FORE))
        wr = minus(at, times(unit(minus(at, el)), FIST))
    return rig.knee(sh, wr, hint, (UPPER, FORE))


def planted(foot, s, stride=None):
    """A foot's place on this body: the same print, as far out as its legs stand."""
    pivot, where, m = foot
    p = tuple(float(v) for v in widen(f'foot{s}', pivot))
    to = (where[0] * WIDE, where[1] * (stride or LEGS), where[2])
    return Rigid(m, minus(to, apply(m, p)))


class Bones:
    """A pose solved: `seg[name]` a bone's move from rest to its place, turned
    to `facing`, and the joints there."""

    def __init__(self, pose, facing):
        r, f = trace.facing_axes(facing)
        self.face = face = Rigid(((r[0], f[0], 0.0), (r[1], f[1], 0.0), (0.0, 0.0, 1.0)))
        self.pose = pose
        self.fell = 0.0 if LEGS == 1 or pose.laid else pose.hip[2] * (LEGS - 1) - DOWN_       # how much lower than the lean man's the hips are, and the hands with them
        hips = shift((*pose.hip[:2], pose.hip[2] + self.fell)).after(about(PELVIS, compose(turn_z(pose.hipyaw), turn_u(-pose.lean))))
        chest = hips.after(about(WAIST, compose(turn_z(pose.yaw), compose(turn_v(pose.roll), turn_u(-pose.bend - (0.0 if abs(pose.lean) > 1 else STOOP)))))).after(shift((0.0, 0.0, pose.lift)))
        head = chest.after(about(NECK, compose(turn_z(pose.turn), turn_u(-pose.nod))))
        seg = {'hips': hips, 'chest': chest, 'head': head}
        self.short = 0.0
        SHOULDER, ELBOW, WRIST, HIP, KNEE, ANKLE = (OWN[k] for k in ('shoulder', 'elbow', 'wrist', 'hip', 'knee', 'ankle'))
        for s in SIDES:
            sh = chest(SHOULDER[s])
            goal = pose.hands.get(s)
            if goal is not None and self.fell:
                goal = ((*goal[0][:2], goal[0][2] + self.fell), *goal[1:])
            if goal is not None and pose.free:                    # an empty hand goes as far out as its shoulder is; one with something in it keeps to the thing's own place
                x, y, z = goal[0]
                flat = abs(pose.lean) > 1                                                                             # on their back: ahead is up
                side = APART * min(max((abs(x) - 3.6) / 1.2, 0.0), 1.0) * (flat or z - self.fell < 25 and not pose.laid)      # and clear of the hips, where it hangs beside them
                over = BELLY * (abs(x) < 3.4 and (flat or z - self.fell > 22))                                        # and one laid on the belly as far ahead as that is
                goal = ((x + (FAR + side) * s, y + over * (not flat), z + (over * 1.15 + .25 * (BELLY > 0)) * flat), *goal[1:])
            if goal is None:                                      # hanging, whatever the chest does
                down = apply(turn_u(0.0), (0.0, 0.0, 1.0))
                el = plus(sh, minus(ELBOW[s], SHOULDER[s]))
                wr = plus(el, minus(WRIST[s], ELBOW[s]))
                if APART and not pose.laid:                       # clear of wide hips
                    el = plus(sh, times(unit(plus(minus(el, sh), (.45 * APART * s, 0.0, 0.0))), size(minus(el, sh))))
                    wr = plus(el, times(unit(plus(minus(WRIST[s], ELBOW[s]), (.55 * APART * s, 0.0, 0.0))), size(minus(WRIST[s], ELBOW[s]))))
                hint = (0.4 * s, -1.0, 0.0)
            else:
                at, hint = goal[0], goal[1]
                # the wrist stands FIST short of the fist's middle, along the forearm
                wr = at
                for _ in range(6):
                    el = rig.knee(sh, wr, hint, (UPPER, FORE))
                    wr = minus(at, times(unit(minus(at, el)), FIST))
                self.short = max(self.short, size(minus(wr, sh)) - UPPER - FORE)
                el = rig.knee(sh, wr, hint, (UPPER, FORE))
                if SHARED and not pose.free:                      # below the elbow it is everyone's picture, so the elbow is where the lean man has it
                    el = lean_elbow(chest, s, at, hint)
                    wr = minus(at, times(unit(minus(at, el)), FIST))
            a0, b0 = minus(ELBOW[s], SHOULDER[s]), minus(WRIST[s], ELBOW[s])
            a1, b1 = minus(el, sh), minus(wr, el)
            up = Rigid(between(a0, a1))
            up = Rigid(up.m, minus(sh, apply(up.m, SHOULDER[s]))) if not (SHARED and goal is not None and not pose.free) else Rigid(up.m, minus(el, apply(up.m, ELBOW[s])))
            palm = goal[2] if goal is not None and len(goal) > 2 else None
            fo = between(b0, b1) if palm is None else framed(b0, (-1.0 * s, 0.0, 0.0), b1, palm)
            fo = Rigid(fo, minus(el, apply(fo, ELBOW[s])))
            seg[f'up{s}'], seg[f'fore{s}'] = up, fo
            hp = hips(HIP[s])
            foot = pose.feet.get(s)
            ft = Rigid() if foot is None else Rigid(foot[2], minus(foot[1], apply(foot[2], foot[0]))) if LEAN else planted(foot, s, pose.stride and 1 + (LEGS - 1) * (1 - pose.stride))
            an = ft(AT_FOOT[s])
            self.short = max(self.short, size(minus(an, hp)) - (THIGH + SHIN) * LEGS)
            kn = rig.knee(hp, an, pose.knees.get(s, (0.12 * s, 1.0, 0.0)), (THIGH * LEGS, SHIN * LEGS))
            th = between(minus(KNEE[s], HIP[s]), minus(kn, hp))
            sn = between(minus(ANKLE[s], KNEE[s]), minus(an, kn))
            seg[f'thigh{s}'] = Rigid(th, minus(hp, apply(th, HIP[s])))
            seg[f'shin{s}'] = Rigid(sn, minus(kn, apply(sn, KNEE[s])))
            seg[f'foot{s}'] = ft
        self.own = dict(seg)                                      # in their own frame, before the facing
        self.seg = {k: face.after(v) for k, v in seg.items()}

    def at(self, name, p):
        """A rest point of a bone, in the model's terms."""
        return self.seg[name](p if LEAN else tuple(float(v) for v in widen(name, p)))

    def own_at(self, name, p):
        return self.own[name](p if LEAN else tuple(float(v) for v in widen(name, p)))

    def fist(self, s):
        """The fist's middle at rest, for its forearm's bone."""
        return plus(WRIST[s], times(unit(minus(WRIST[s], ELBOW[s])), FIST))


def screen(p):
    """A model point on the frame: px right and down of the ground point."""
    return ((p[0] - p[1]) / G, (p[0] + p[1]) / (2.0 * G) - p[2])
