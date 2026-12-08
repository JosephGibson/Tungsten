"""Rigs: limbs posed from their bones' lengths, and a figure's skeleton
from its proportions.

Use it to pose a figure from a skeleton rather than draw each frame by hand:
a limb of two bones takes its middle joint from its two ends and the side
it bends toward (`two_bone` on the screen, `knee` in 3D), so a pose is a few
end points a frame; `strand` gives a limb its width along its points, and
`human` a standing figure's joints from its head's size, the canon of 7.5
heads example 01's statue is drawn on.
"""
import math

from .trace import dot, unit

# A standing figure's joints in head units, facing the viewer: x out from
# the midline toward the figure's left, y down from the crown, the arms
# hanging with the wrists at the hips. Taken from example 01's statue (a
# head 15 px, its crown at (61, 13)): shoulders, the right elbow and the
# knees' height are hers.
HUMAN = {
    'crown': (0.0, 0.0), 'chin': (0.0, 1.0), 'neck': (0.0, 1.65),
    'shoulder': (0.87, 1.8), 'elbow': (1.2, 3.13), 'wrist': (1.25, 4.05),
    'hip': (0.55, 3.75), 'knee': (0.5, 5.67), 'ankle': (0.45, 7.25), 'sole': (0.45, 7.5),
}
# Each limb's root, middle and end joint.
LIMBS = (('shoulder', 'elbow', 'wrist'), ('hip', 'knee', 'ankle'))
# The joints a limb's end carries when a pose moves it.
CARRIED = {'ankle': ('sole',)}


def knee(hip, ankle, out, lengths):
    """The knee of a two-bone leg from `hip` to `ankle` in 3D, its bones'
    `lengths` (thigh, shin), bending toward `out`; an ankle out of reach
    straightens the leg toward it."""
    thigh, shin = lengths
    dx = [ankle[i] - hip[i] for i in range(3)]
    dist = max(1e-6, dot(dx, dx) ** 0.5)
    reach = min(dist, thigh + shin - 1e-3)
    along = (thigh * thigh - shin * shin + reach * reach) / (2 * reach)
    side = max(0.0, thigh * thigh - along * along) ** 0.5
    axis = [c / dist for c in dx]
    perp = [out[i] - dot(out, axis) * axis[i] for i in range(3)]
    perp = unit(perp)
    return tuple(hip[i] + axis[i] * along + perp[i] * side for i in range(3))


def two_bone(root, target, upper, lower, bend):
    """Joint and reachable end for a two-bone limb; bend picks the joint side.
    A target past the limb's length, or nearer its root than the bones'
    difference, gives the end nearest it the limb can reach."""
    dx, dy = target[0] - root[0], target[1] - root[1]
    distance = max(math.hypot(dx, dy), 1e-6)
    ux, uy = dx / distance, dy / distance
    reach = min(max(distance, abs(upper - lower) + 1e-3), upper + lower - 1e-3)
    end = (root[0] + ux * reach, root[1] + uy * reach)
    along = (upper * upper - lower * lower + reach * reach) / (2 * reach)
    side = math.sqrt(max(upper * upper - along * along, 0.0))
    # (uy, -ux) points forward (+x) for a limb hanging straight down.
    joint = (root[0] + ux * along + uy * side * bend, root[1] + uy * along - ux * side * bend)
    return joint, end


def strand(points, widths):
    """A polygon along `points`, each point its own width wide: a limb with
    its muscles' swell, or a horn's taper."""
    left, right = [], []
    n = len(points)
    for i, (x, y) in enumerate(points):
        a, b = points[max(0, i - 1)], points[min(n - 1, i + 1)]
        dx, dy = b[0] - a[0], b[1] - a[1]
        length = math.hypot(dx, dy) or 1.0
        nx, ny = -dy / length, dx / length
        w = widths[i] / 2
        left.append((x + nx * w, y + ny * w))
        right.append((x - nx * w, y - ny * w))
    return left + right[::-1]


def human(head, heads=7.5, at=(0.0, 0.0), pose=None):
    """A standing figure's joints in pixels, facing the viewer, y down: `head`
    px a head and `heads` heads tall (below the chin stretched to fit), its
    crown at `at`. A joint on the midline keeps its name (`neck`); one on
    each side takes `_r` for the figure's right, on the screen's left, and
    `_l` for its left. `pose` moves a wrist or an ankle (`{"ankle_l": (x,
    y)}`), its elbow or knee following through `two_bone` with the rest's
    bone lengths, bent to the rest's side, and an ankle's sole with it; an
    end out of reach stops at the limb's full length."""
    pose = dict(pose or {})
    ends = {end + side for _, _, end in LIMBS for side in ('_r', '_l')}
    if set(pose) - ends:
        raise ValueError(f'pose names {sorted(set(pose) - ends)}, not one of {sorted(ends)}')
    stretch = (heads - 1) / 6.5

    def place(x, y, side):
        y = y if y <= 1.0 else 1.0 + (y - 1.0) * stretch
        return (at[0] + side * x * head, at[1] + y * head)

    joints = {}
    for name, (x, y) in HUMAN.items():
        if x == 0:
            joints[name] = place(x, y, 1)
        else:
            joints[name + '_r'] = place(x, y, -1)
            joints[name + '_l'] = place(x, y, 1)
    for side in ('_r', '_l'):
        for root, middle, end in LIMBS:
            target = pose.get(end + side)
            if target is None:
                continue
            a, b, c = joints[root + side], joints[middle + side], joints[end + side]
            ux, uy = c[0] - a[0], c[1] - a[1]
            bend = 1.0 if (b[0] - a[0]) * uy - (b[1] - a[1]) * ux >= 0 else -1.0
            joints[middle + side], joints[end + side] = two_bone(
                a, target, math.dist(a, b), math.dist(b, c), bend)
            dx, dy = joints[end + side][0] - c[0], joints[end + side][1] - c[1]
            for carried in CARRIED.get(end, ()):
                x, y = joints[carried + side]
                joints[carried + side] = (x + dx, y + dy)
    return joints
