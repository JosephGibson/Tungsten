"""The toolkit's `sdf.trace`, with the finished rays dropped: rays start at the
parts' bounds, and a shadow ray stops when it is dark or clear of the model. It
is the people's own, since their accepted pictures were drawn by it.
"""
import exact
import numpy as np
from toolkit.sdf import GROUND, RIGHT, DOWN, TOWARD, LIGHT, along, point, ground_at, clamp, Frame
from toolkit.vec import unit


def trace(model, size, anchor, texels=3, light=LIGHT, steps=90, inside=None):
    width, height = int(round(int(size[0]) * texels)), int(round(int(size[1]) * texels))
    gx, gy = (g.reshape(-1) for g in ground_at(size, anchor, texels))
    base = np.stack([GROUND * gx, GROUND * gy, np.zeros_like(gx)], -1)
    d = point((-TOWARD[0], -TOWARD[1], -TOWARD[2]))
    count = width * height
    near, far = np.full(count, np.inf), np.full(count, -np.inf)
    want = np.ones(count, bool) if inside is None else inside.reshape(-1)
    for part in model.parts:
        c, r = part.bound
        r = r + .05
        oc = base - c
        b = along(oc, d)
        disc = b * b - (exact.total(oc * oc, -1) - r * r)
        on = (disc > 0) & want
        s = np.sqrt(disc[on])
        near[on] = np.minimum(near[on], -b[on] - s)
        far[on] = np.maximum(far[on], -b[on] + s)
    live = np.nonzero(near < np.inf)[0]
    t = np.where(near < np.inf, near, 0.0)
    hit = np.zeros(count, bool)
    for _ in range(steps):
        if len(live) == 0:
            break
        dist = model.distance(base[live] + t[live, None] * d)
        done = dist < 0.02
        hit[live[done]] = True
        go = live[~done]
        t[go] += np.maximum(dist[~done] * 0.9, 0.012)
        live = go[t[go] <= far[go]]
    found = np.nonzero(hit)[0]
    p = base[found] + t[found, None] * d
    _, which = model.distance(p, nearest=True)
    grad = []
    for axis in range(3):
        step = np.zeros(3)
        step[axis] = 0.03
        grad.append(model.distance(p + step) - model.distance(p - step))
    size_of = np.maximum(np.sqrt(exact.sq(grad[0]) + exact.sq(grad[1]) + exact.sq(grad[2])), 1e-9)
    normal = np.stack([g / size_of for g in grad], -1)
    closed = np.zeros(len(found))
    for h, w in ((0.25, 1.0), (0.6, 0.5), (1.2, 0.25), (2.2, 0.125), (3.5, 0.0625)):
        closed += (h - model.distance(p + normal * h)) * w
    occlusion = clamp(1.0 - 0.55 * closed)
    vl = unit(light)
    key = unit(tuple(vl[0] * r + vl[1] * e + vl[2] * v for r, e, v in zip(RIGHT, DOWN, TOWARD)))
    k = point(key)
    shadow, gone = np.ones(len(found)), np.full(len(found), 0.25)
    facing = along(normal, key) > -.3                      # what faces away is dark without a ray
    live = np.nonzero(facing)[0]
    for _ in range(26):
        if len(live) == 0:
            break
        dd = model.distance(p[live] + normal[live] * 0.05 + gone[live, None] * k)
        shadow[live] = np.minimum(shadow[live], clamp(6.0 * dd / gone[live]))
        gone[live] += clamp(dd, 0.15, 2.5)
        live = live[(gone[live] < 16.0) & (shadow[live] > 0.0)]
    rested = p.copy()
    for i, part in enumerate(model.parts):
        on = which == i
        if part.rest is not None and on.any():
            rested[on] = part.rest(p[on])

    def grid(values, fill, kind=np.float64, shape=()):
        out = np.full((count,) + shape, fill, kind)
        out[found] = values
        return out.reshape((height, width) + shape)
    return Frame(size=(int(size[0]), int(size[1])), anchor=anchor, texels=texels, width=width, height=height,
                 light=vl, key=key, names=[q.name for q in model.parts], materials=[q.material for q in model.parts],
                 hit=hit.reshape(height, width), part=grid(which, -1, np.int64), depth=grid(t[found], np.inf),
                 normal=grid(normal, 0.0, shape=(3,)), point=grid(p, 0.0, shape=(3,)), rested=grid(rested, 0.0, shape=(3,)),
                 occlusion=grid(occlusion, 1.0), shadow=grid(shadow, 1.0))


def hits(model, size, anchor):
    """Which part each ray of one a px strikes, -1 where none: no light, no shade."""
    gx, gy = (g.reshape(-1) for g in ground_at(size, anchor, 1))
    base = np.stack([GROUND * gx, GROUND * gy, np.zeros_like(gx)], -1)
    d = point((-TOWARD[0], -TOWARD[1], -TOWARD[2]))
    near, far = np.full(len(base), np.inf), np.full(len(base), -np.inf)
    for part in model.parts:
        c, r = part.bound
        oc = base - c
        b = along(oc, d)
        disc = b * b - (exact.total(oc * oc, -1) - r * r)
        on = disc > 0
        s = np.sqrt(disc[on])
        near[on] = np.minimum(near[on], -b[on] - s)
        far[on] = np.maximum(far[on], -b[on] + s)
    live = np.nonzero(near < np.inf)[0]
    t = np.where(near < np.inf, near, 0.0)
    out = np.full(len(base), -1)
    for _ in range(70):
        if len(live) == 0:
            break
        dist = model.distance(base[live] + t[live, None] * d)
        done = dist < 0.03
        if done.any():
            on = live[done]
            out[on] = model.distance(base[on] + t[on, None] * d, nearest=True)[1]
        go = live[~done]
        t[go] += np.maximum(dist[~done] * 0.95, 0.02)
        live = go[t[go] <= far[go]]
    return out
