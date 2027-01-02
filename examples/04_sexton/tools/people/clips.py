"""The clips a body is drawn in: a pose a frame, and how long a frame shows,
one time for all of them or one each.

`LOW` names those that are low down all the way. What the hands do in a fight,
and in the clips that borrow a body, is `fight.py`'s, which adds its stances
here as one more clip.
"""
from rigging import *


class Clip:
    def __init__(self, ms, poses, loop=True):
        self.ms, self.poses, self.loop = ms, poses, loop


def stand(s, u=0.0, v=0.0, out=0.0):
    """A foot flat on the ground, moved from rest, its toe turned out."""
    return (SOLE[s], (SOLE[s][0] + u * s, SOLE[s][1] + v, SOLE[s][2]), turn_z(out * s))


def idle():
    """Weight on the left leg, the shoulders low; a breath of two texels."""
    out = []
    for lift in (0.0, 1 / 3, 2 / 3, 1 / 3):
        hands = {-1: ((-2.9, 3.75, 23.3 + lift), (-1.0, -0.55, -0.15))}         # a thumb in the belt
        out.append(Pose(hip=(-0.55, 0.0, -0.15), bend=0.13, roll=0.05, nod=-0.18, lift=lift - 0.2, hands=hands, free=True,
                        feet={1: stand(1, 0.5, 0.9, 0.22), -1: stand(-1, 0.0, -0.4, 0.12)}))
    return Clip(240, out)


# The walk: 60 px of ground a second, a frame 100 ms, so 6 px a frame. The
# planted foot rolls heel to toe over three frames while the other swings.
PACE = 6.0
PLANT = ((7.4, 'heel', 0.26), (7.4 - PACE, 'sole', 0.0), (7.4 - 2 * PACE, 'toe', -0.38))
SWING = ((-8.2, 2.7, -0.80), (-0.8, 3.0, -0.28), (5.6, 1.4, 0.20))
DROP = (-1.35, -0.55, -0.75)


def step_foot(s, planted, i):
    if planted:
        ahead, kind, pitch = PLANT[i]
        pivot = {'heel': HEEL, 'sole': SOLE, 'toe': TOE}[kind][s]
        return pivot, (pivot[0] * 0.82, ahead * G + pivot[1] - SOLE[s][1], pivot[2]), turn_u(pitch)
    ahead, up, pitch = SWING[i]
    return SOLE[s], (SOLE[s][0] * 0.82, ahead * G, SOLE[s][2] + up), turn_u(pitch)


def strides():
    for k in range(6):
        right = k < 3
        i = k % 3
        yield k, i, right, {1: step_foot(1, right, i), -1: step_foot(-1, not right, i)}


def walk():
    out = []
    # the arms against the legs: a hand's way ahead of its shoulder, in units
    swing = (-4.8, -1.8, 2.4, 4.8, 1.8, -2.4)
    for k, i, right, feet in strides():
        hands = {}
        for s in SIDES:
            a = swing[k] * (1 if s == 1 else -1)
            hands[s] = ((s * (5.5 - 0.10 * abs(a)), -0.4 + a, 18.9 + DROP[i] + 0.055 * a * a + (0.5 if a > 0 else 0.0)), (0.35 * s, -1.0, -0.1))
        yaw = -0.10 * swing[k] / 4.8                                  # a shoulder goes with its hand
        out.append(Pose(hip=(0.35 if right else -0.35, -0.5, DROP[i]), stride=.45, lean=0.07, bend=0.07, yaw=yaw, hipyaw=-0.6 * yaw, roll=0.03 if right else -0.03, nod=-0.20, turn=-0.4 * yaw,
                        feet=feet, hands=hands, free=True, wind=(0.0, -0.9 - 0.5 * (i == 2))))
    return Clip(100, out)


def work():
    """Bowed over something at the waist: the left hand holds it, the right
    comes down on it and lifts again."""
    out = []
    for up, ahead, dip in ((27.6, 6.6, 0.0), (28.6, 6.0, -0.05), (22.4, 8.6, 0.10), (23.4, 8.2, 0.07)):
        hands = {1: ((2.9, ahead + 0.9, up), (0.9, -0.6, -0.2)), -1: ((-2.5, 8.4, 21.4), (-0.95, -0.55, -0.2), (0.8, 0.2, 0.5))}
        out.append(Pose(hip=(0.1, -1.2, -0.45), lean=0.10, bend=0.24 + dip, yaw=0.10 - dip, nod=0.34 + dip,
                        feet={1: stand(1, 0.7, -1.5, 0.25), -1: stand(-1, 0.6, 2.3, 0.10)}, hands=hands))
    return Clip(150, out)


# ---- low down
def on_toe(s, u=0.0, v=0.0, pitch=-0.4, out=0.0):
    """A foot on its toe, the heel off the ground."""
    return (TOE[s], (TOE[s][0] + u * s, TOE[s][1] + v, TOE[s][2]), compose(turn_z(out * s), turn_u(pitch)))


def down(s, pivot, v, z, pitch, u=0.0, out=0.0):
    """A foot by one point of its sole, `v` ahead and `z` up, pitched toe up."""
    p = pivot[s]
    return (p, (p[0] + u * s, v, z), compose(turn_z(out * s), turn_u(pitch)))


def sit():
    """On a seat 14 px high, the hands on the thighs, a breath."""
    return Clip(520, [Pose(hip=(0.0, -2.6, -4.7), laid=True, bend=0.13, nod=0.02, lift=l - .2, free=True,
                           hands={1: ((3.0, 4.1, 15.9 + l), (0.9, -0.55, 0.25), (-0.30, 0.1, -0.9)), -1: ((-2.8, 4.6, 15.8 + l), (-0.9, -0.5, 0.25), (0.30, 0.1, -0.9))},
                           feet={1: stand(1, 0.75, 5.9, 0.16), -1: stand(-1, 0.55, 6.7, 0.10)}, knees={1: (0.22, 1.0, 0.2), -1: (-0.18, 1.0, 0.2)}) for l in (0.0, 2 / 3)])


def kneel():
    """On both knees, the hands folded, the head bowed."""
    return Clip(520, [Pose(hip=(0.0, -1.9, -9.9), lean=0.03, bend=0.16, nod=0.55, lift=l - .2, free=True,
                           hands={1: ((0.62, 5.3, 19.3), (0.85, -0.35, -0.6), (-1.0, 0.0, 0.1)), -1: ((-0.62, 5.3, 19.3), (-0.85, -0.35, -0.6), (1.0, 0.0, 0.1))},
                           feet={s: down(s, TOE, -9.6, 0.35, -1.42, -0.5) for s in SIDES}, knees={s: (0.10 * s, 0.55, -1.0) for s in SIDES}) for l in (0.0, 2 / 3)])


def crouch():
    """Still and low: the left foot flat before them, the right knee by the ground, a hand down to steady it."""
    return Clip(520, [Pose(hip=(0.2, -2.9, -9.9), lean=0.22, bend=0.20, yaw=0.10, nod=-0.40, turn=-0.08, lift=l - .2, free=True,
                           hands={1: ((4.3, 5.4, 9.2), (0.8, -0.8, 0.0)), -1: ((-3.8, 6.5, 14.7), (-1.0, -0.45, 0.15), (0.3, -0.1, -0.9))},
                           feet={1: down(1, TOE, -5.2, 0.05, -1.0, 0.5, 0.18), -1: stand(-1, 0.7, 4.6, 0.12)}, knees={1: (0.35, 1.0, -0.4), -1: (-0.25, 1.0, 0.5)}) for l in (0.0, 1 / 3)])


# sneaking: the walk's feet, slower and shorter, the knees bent all the way, each foot let down on its toe
CREEP = 4.4
LAID = ((5.0, 'toe', -0.16), (5.0 - CREEP, 'sole', 0.0), (5.0 - 2 * CREEP, 'toe', -0.44))
DRAWN = ((-6.0, 2.4, -0.86), (-0.6, 3.6, -0.46), (4.0, 2.2, -0.24))
SINK = (-5.9, -5.3, -5.6)


def sneak():
    """Moving low: bent over their own feet, the arms drawn in and ahead."""
    out = []
    swing = (-2.6, -1.0, 1.4, 2.6, 1.0, -1.4)
    for k, i, right, _ in strides():
        feet = {}
        for s, planted in ((1, right), (-1, not right)):
            ahead, x, pitch = (LAID if planted else DRAWN)[i]
            if planted:
                pivot = {'sole': SOLE, 'toe': TOE}[x][s]
                feet[s] = (pivot, (pivot[0] * .92, ahead * G + pivot[1] - SOLE[s][1], pivot[2]), turn_u(pitch))
            else:
                feet[s] = (SOLE[s], (SOLE[s][0] * .92, ahead * G, SOLE[s][2] + x), turn_u(pitch))
        hands = {}
        for s in SIDES:
            a = swing[k] * (1 if s == 1 else -1)
            hands[s] = ((s * 6.3, 4.4 + a, 20.3 + SINK[i] + .25 * a), (0.75 * s, -1.0, -0.15))
        yaw = -0.09 * swing[k] / 2.6
        out.append(Pose(hip=(0.3 if right else -0.3, -1.6, SINK[i]), lean=0.24, bend=0.18, yaw=yaw, hipyaw=-0.5 * yaw, roll=0.03 if right else -0.03, nod=-0.38, turn=-0.5 * yaw,
                        feet=feet, hands=hands, free=True, wind=(0.0, -0.5)))
    return Clip(150, out)


def lie():
    """On the back, asleep or dead: the feet fall open, a hand on the belly."""
    return Clip(1000, [Pose(hip=(0.0, 0.4, -17.6), laid=True, lean=-1.545, bend=0.0, nod=0.10, turn=0.06, free=True,
                            hands={1: ((6.2, 2.3, 1.9), (0.9, 0.1, 0.5), (0.2, 0.1, 1.0)), -1: ((-1.1, -1.6, 7.1), (-1.0, 0.1, 0.25), (0.1, -0.1, -1.0))},
                            feet={1: down(1, HEEL, 19.6, 0.75, 1.36, 0.5, 0.42), -1: down(-1, HEEL, 19.9, 0.75, 1.36, 0.1, 0.30)}, knees={s: (0.35 * s, 0.1, 1.0) for s in SIDES})])


# ---- in haste
# The run: 63 px of ground in its six frames, a walk's stride and three quarters. A foot is down for two of them, then off it, past the other's knee and
# out ahead; between two steps nobody's is down.
RUN = 10.5
LANDS = ((3.6, 'sole', 0.0), (3.6 - RUN, 'toe', -0.62))
FLIES = ((-9.6, 4.4, -1.15), (-2.0, 4.8, -0.85), (3.2, 3.2, -0.40), (6.5, 2.4, 0.16))                # low over the ground: a shin laid level, or a knee drawn up, tears a skirt
BOB = (-1.7, -0.9, 0.4)
PUMP = (-0.95, -0.15, 0.80)                                               # how far ahead the hand on the landing foot's side is, of all it swings


def run():
    """Bent into it, the elbows shut, each fist from the hip to the breast."""
    out = []
    for k in range(6):
        i, right = k % 3, k < 3
        feet, hands = {}, {}
        for s in SIDES:
            n = (k + (0 if s == 1 else 3)) % 6
            if n < 2:
                ahead, kind, pitch = LANDS[n]
                pivot = {'sole': SOLE, 'toe': TOE}[kind][s]
                feet[s] = (pivot, (pivot[0] * 0.80, ahead * G + pivot[1] - SOLE[s][1], pivot[2]), turn_u(pitch))
            else:
                ahead, up, pitch = FLIES[n - 2]
                feet[s] = (SOLE[s], (SOLE[s][0] * 0.80, ahead * G, SOLE[s][2] + up), turn_u(pitch))
            a = PUMP[i] * (1 if (s == 1) == right else -1)
            hands[s] = ((s * (5.5 - 1.35 * a - 1.25 * a * a), 3.2 + 6.8 * a, 21.4 + BOB[i] + 3.6 * a + 2.0 * a * a), (.40 * s, -.85 + .2 * a, -.55 - .40 * a))
        yaw = -0.24 * PUMP[i] * (1 if right else -1)
        out.append(Pose(hip=(0.3 if right else -0.3, -1.2, BOB[i]), stride=.45, lean=0.24, bend=0.12, yaw=yaw, hipyaw=-0.5 * yaw, roll=0.03 if right else -0.03, nod=-0.36, turn=-0.6 * yaw,
                        feet=feet, hands=hands, free=True, wind=(0.0, -2.0 - 0.6 * (i == 2))))
    return Clip(80, out)


def hurt():
    """Knocked back on the heels, the arms left behind."""
    return Clip(180, [Pose(hip=(0.3, -2.0, -1.9), lean=-0.19, bend=0.02, yaw=0.26, hipyaw=0.10, roll=0.05, nod=0.16, turn=-0.18, free=True, wind=(0.0, 0.4),
                           hands={1: ((7.2, 6.4, 27.4), (0.9, -0.5, -0.4)), -1: ((-7.0, 8.0, 25.2), (-0.9, -0.4, -0.5))},
                           feet={1: stand(1, 0.9, -4.6, 0.38), -1: down(-1, HEEL, 1.9, 0.05, 0.30, 0.6, 0.10)})], loop=False)


def fall():
    """Struck off their feet, down on the seat and over on the back. The last is the body, and stays."""
    lain = vars(lie().poses[0])
    return Clip((110, 120, 130, 1000), [
        Pose(hip=(0.3, -2.0, -1.9), lean=-0.19, bend=0.02, yaw=0.28, hipyaw=0.12, roll=0.05, nod=0.22, turn=-0.20, free=True, wind=(0.0, 0.2),
             hands={1: ((8.6, 3.6, 30.6), (0.9, -0.4, -0.5)), -1: ((-8.2, 6.4, 28.4), (-0.9, -0.3, -0.6))},
             feet={1: stand(1, 0.9, -3.4, 0.36), -1: down(-1, HEEL, 3.0, 0.3, 0.32, 0.6, 0.11)}),
        Pose(hip=(0.2, -6.0, -9.6), lean=-0.30, bend=0.12, yaw=0.20, roll=0.10, nod=0.40, turn=-0.10, free=True, wind=(0.0, 1.8),
             hands={1: ((8.2, -0.8, 21.6), (0.8, -0.6, -0.6)), -1: ((-7.0, 2.2, 22.8), (-0.9, -0.5, -0.5))},
             feet={1: stand(1, 0.9, 1.6, 0.34), -1: down(-1, HEEL, 5.6, 1.6, 0.50, 0.6, 0.14)}, knees={1: (0.45, 1.0, 0.3), -1: (-0.30, 1.0, 0.3)}),
        Pose(hip=(0.1, -3.4, -17.0), laid=True, lean=-0.24, bend=0.16, yaw=0.08, nod=0.26, turn=0.0, free=True,
             hands={1: ((6.9, -8.6, 2.2), (0.7, -0.8, 0.5)), -1: ((-7.4, -2.6, 4.6), (-1.0, -0.6, 0.4))},
             feet={1: stand(1, 1.0, 9.6, 0.34), -1: down(-1, HEEL, 11.4, 0.05, 0.30, 0.7, 0.16)}, knees={1: (0.50, 0.4, 1.0), -1: (-0.30, 0.4, 1.0)}),
        Pose(**{**lain, 'hands': {1: ((12.4, -13.4, 1.4), (0.7, 0.9, 0.3), (0.1, 0.1, 1.0)), -1: ((-9.6, -2.8, 1.5), (-1.0, 0.1, 0.4), (-0.1, 0.1, 1.0))},
                'feet': {1: down(1, HEEL, 15.0, 0.75, 1.10, 2.6, 0.75), -1: down(-1, HEEL, 20.0, 0.75, 1.36, 0.6, 0.34)},
                'knees': {1: (1.0, 0.2, 0.55), -1: (-0.30, 0.1, 1.0)}})], loop=False)


# ---- at something
def stoop():
    """Down to the ground with both hands. The last is how low they stay."""
    feet = {1: stand(1, 0.8, 0.4, 0.26), -1: stand(-1, 0.7, 1.6, 0.12)}
    deep = {1: on_toe(1, 0.8, 0.2, -0.45, 0.26), -1: stand(-1, 0.7, 1.8, 0.12)}
    knees = {1: (0.40, 1.0, 0.1), -1: (-0.34, 1.0, 0.1)}
    return Clip((120, 130, 600), [Pose(hip=(0.0, v, z), lean=lean, bend=bend, nod=nod, feet=f, knees=knees,
                           hands={s: ((s * x, y, up), (0.9 * s, -0.7, 0.1), (-1.0 * s, 0.0, 0.2)) for s in SIDES})
                      for (v, z), (lean, bend, nod), f, (x, y, up) in (((-1.8, -1.8), (0.20, 0.24, 0.16), feet, (4.6, 7.8, 18.6)),
                                                                     ((-2.9, -6.2), (0.35, 0.34, 0.04), feet, (4.3, 8.0, 12.2)),
                                                                     ((-3.0, -10.4), (0.42, 0.38, -0.06), deep, (3.9, 7.8, 6.6)))], loop=False)


def reach():
    """A step of the shoulder after the hand."""
    return Clip(240, [Pose(hip=(-0.2, 1.1, -0.7), lean=0.10, bend=0.16, yaw=-0.26, hipyaw=-0.08, nod=-0.10, turn=0.20,
                           feet={1: stand(1, 0.7, -1.9, 0.30), -1: stand(-1, 0.4, 2.4, 0.10)})], loop=False)


def shovel():
    """The blade in, the haft pressed down, the load up, and over the left side."""
    feet = {1: stand(1, 1.0, -3.6, 0.45), -1: stand(-1, 0.9, 3.8, 0.10)}
    return Clip((240, 260, 160, 300), [Pose(hip=hip, lean=lean, bend=bend, yaw=yaw, hipyaw=.4 * yaw, nod=nod, turn=-.5 * yaw, feet=feet, knees={1: (0.35, 1.0, 0.1), -1: (-0.25, 1.0, 0.1)})
                      for hip, lean, bend, yaw, nod in (((0.0, 0.6, -4.2), 0.24, 0.30, -0.14, 0.02), ((0.0, -0.9, -5.2), 0.22, 0.28, 0.05, 0.06),
                                                        ((0.0, -0.3, -2.4), 0.10, 0.20, -0.10, 0.08), ((-0.5, 0.4, -1.5), 0.04, 0.14, -0.52, 0.02))])


def haul():
    """Hand over hand: up on the toes to take it, then the weight goes down with it."""
    out = []
    for s in (1, -1):
        for z, lean, bend, nod, roll in ((-0.55, -0.02, -0.04, -0.20, 0.06), (-2.9, 0.06, 0.22, -0.10, 0.03)):
            out.append(Pose(hip=(0.0, -1.6, z), lean=lean, bend=bend, yaw=-0.10 * s, roll=-roll * s, nod=nod, turn=.06 * s, feet={1: stand(1, 1.0, -2.8, 0.34), -1: stand(-1, 0.9, 2.6, 0.12)}))
    return Clip((170, 210, 170, 210), out)


LOW = ('sit', 'kneel', 'crouch', 'sneak', 'lie')
CLIPS = {'idle': idle(), 'walk': walk(), 'work': work(), 'sit': sit(), 'kneel': kneel(), 'crouch': crouch(), 'sneak': sneak(), 'lie': lie(),
         'run': run(), 'stoop': stoop(), 'reach': reach(), 'shovel': shovel(), 'haul': haul(), 'hurt': hurt(), 'fall': fall()}
FACINGS = ('s', 'se', 'e', 'ne', 'n')                    # sw, w and nw are se, e and ne mirrored
