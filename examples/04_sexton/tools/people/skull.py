"""The head as one surface: what a face is painted on, what hair, beards, scars
and hats lie over and are cut by. A face is a row of numbers over it, as a body
is over the skeleton. All at rest, on the head's bone.
"""
import functools
from solid import *

E_ = sdf.ellipsoid
FACE = {                       # width, jaw, chin, brow, nose, cheekbone, how hollow, how far the sockets are let in, lip
    'man': dict(w=1.0, jaw=1.13, chin=.93, brow=.52, nose=1.0, bone=.74, hollow=.0, sock=.50, lip=.24),
    'woman': dict(w=.955, jaw=.87, chin=.56, brow=.36, nose=.74, bone=.72, hollow=.0, sock=.40, lip=.32),
    'man_gaunt': dict(w=.965, jaw=.90, chin=.80, brow=.56, nose=1.06, bone=.80, hollow=.62, sock=.66, lip=.18),
    'woman_gaunt': dict(w=.93, jaw=.80, chin=.60, brow=.42, nose=.80, bone=.78, hollow=.56, sock=.56, lip=.24),
    'man_full': dict(w=1.03, jaw=1.17, chin=.90, brow=.50, nose=1.02, bone=.72, hollow=.0, sock=.44, lip=.26, full=1.0),
    'woman_full': dict(w=.99, jaw=.98, chin=.62, brow=.34, nose=.74, bone=.70, hollow=.0, sock=.36, lip=.33, full=1.0),
}
FACES_OF = tuple(FACE)
EYE = (1.06, 38.45)                                                       # how far out, how high


def smax(a, b, k):
    return -smin(-a, -b, k)


def skull(q, kind='man', nose=True, ears=True):
    """The distance to a face's head."""
    f = FACE[kind]
    x, y, z = q[..., 0], q[..., 1], q[..., 2]
    ax = np.abs(x)
    m = np.stack([ax, y, z], -1)
    d = E_((0, .05, 38.75), (2.5 * f['w'], 2.78, 2.72))(m)
    d = smin(d, E_((0, 1.1, 36.75), (1.86 * f['w'] * f['jaw'], 1.72, 2.0))(m), .8)            # the face below the eyes
    d = smin(d, sdf.capsule((0, 2.05, 35.35), (.34 * f['jaw'], 2.0, 35.35), f['chin'])(m), .55)
    d = smin(d, sdf.capsule((1.62 * f['w'] * f['jaw'], .55, 36.25), (.5, 1.9, 35.35), .5)(m), .5)       # the jaw's edge
    d = smin(d, sdf.sphere((1.40 * f['w'], 1.95, 37.72), f['bone'])(m), .5)
    d = smin(d, sdf.capsule((.35, 2.52, 39.28), (1.30 * f['w'], 2.12, 39.32), f['brow'])(m), .45)
    d = smax(d, .56 - ln((m - np.array((EYE[0], 3.05, EYE[1]))) / np.array((1.25, 1.0, .92))) + (.40 - f['sock']) * .5 - .0, .35)
    if f['hollow']:
        d = smax(d, f['hollow'] - ln((m - np.array((1.92 * f['w'], 2.25, 36.45))) / np.array((1.0, 1.3, 1.5))), .4)
    if f.get('full'):                                                              # a heavy body's: cheeks, and flesh under the jaw
        k = f['w'] * f['full']
        d = smin(d, sdf.sphere((1.32 * k, 1.42, 36.42), 1.12)(m), .7)
        d = smin(d, E_((0, .92, 35.15), (1.72 * k, 1.62, .98))(m), .55)
    d = smin(d, sdf.capsule((0, 2.58, 36.30), (.42, 2.45, 36.30), f['lip'])(m), .3)
    if nose:
        n = f['nose']
        d = smin(d, sdf.cone((0, 2.62, 39.0), (0, 3.02 + .32 * n, 37.68), .26, .30 + .14 * n)(m), .28)
        d = smin(d, sdf.sphere((.28 * n, 2.95, 37.55), .24 * n)(m), .15)
    if ears:
        d = smin(d, E_((2.56 * f['w'], -.20, 37.98), (.46, .66, 1.02))(m), .15)
    return d


@functools.lru_cache(maxsize=None)
def front(x, z, kind='man', grow=0.0):
    """How far ahead the face is at (x, z)."""
    ys = np.linspace(4.2, -1, 521)
    d = skull(np.stack([np.full(521, float(x)), ys, np.full(521, float(z))], -1), kind) - grow
    i = int(np.argmax(d <= 0))
    return float(ys[i]) if (d <= 0).any() else 0.0


def on(x, z, kind='man', grow=0.0):
    return (float(x), front(round(float(x), 3), round(float(z), 3), kind, grow), float(z))


def way(x, z, kind='man'):
    """The face's way out at (x, z)."""
    p, e = np.array(on(x, z, kind)), .05
    g = [float(skull((p + e * np.eye(3)[i])[None], kind)[0] - skull((p - e * np.eye(3)[i])[None], kind)[0]) for i in range(3)]
    return unit(tuple(g))


def neck_of(q, r=1.18, grow=0.0):
    """The neck: from between the shoulders to under the jaw, the cords of it either side of the throat."""
    m = np.stack([np.abs(q[..., 0]), q[..., 1], q[..., 2]], -1)
    d = sdf.cone((0, -.62, 32.4), (0, .02, 36.6), r + .22, r)(m)
    d = smin(d, sdf.capsule((1.02, -.35, 36.4), (.34, .86, 33.0), .34)(m), .35)
    return d - grow


def bone_of(kind='man', grow=0.0):
    """For what lies over a head: the head of whichever kind, with no nose to it, grown."""
    return lambda q: skull(q, kind, nose=False, ears=False) - grow


def form(q, kind='man'):
    """The head as two smooth masses: what its broad light is read from."""
    f = FACE[kind]
    d = E_((0, .05, 38.75), (2.5 * f['w'], 2.78, 2.72))(q)
    return smin(d, E_((0, 1.0, 36.6), (1.95 * f['w'] * f['jaw'], 1.95, 2.35))(q), 1.6)


def form_normal(r, kind='man'):
    e = .05
    g = np.stack([form(r + e * np.eye(3)[i], kind) - form(r - e * np.eye(3)[i], kind) for i in range(3)], -1)
    return g / np.maximum(ln(g)[..., None], 1e-9)
