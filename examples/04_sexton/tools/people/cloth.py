"""Cloth: how it hangs from a body in any pose, and how it folds.

A skirt follows a path, waist to hip to knee to hem, between the two legs; a
place on it is how far down that path (`t`, 0 at the hip to 1 at the hem) and
how far round it (`round`, 0 ahead, plus to their left), and its folds are a
function of that place alone. So one description serves every pose and body,
and a fold stays where it was from frame to frame.
"""
import exact
from hook import *

HIP_Z = HIP[1][2]
hash1 = lambda k, s=0.0: np.mod(exact.sin((k + s) * 12.9898 + 4.1) * 43758.5453, 1.0)


def pleat(u, n, seed=0.0, uneven=.5):
    """(1 on a ridge to 0 in a valley, how deep that valley is, .45 to 1.2) at `u` round, -pi to pi: `n` folds, none like the next."""
    v = u + uneven * (.62 * exact.sin(2 * u + seed) + .38 * exact.sin(3 * u + 2.3 * seed + 1)) * 3.2 / n
    a = n * v / 2 + seed
    return exact.raised(np.abs(exact.cos(a)), 1.45), .45 + .75 * hash1(np.floor(a / np.pi), seed)


class Skirt:
    """The shape a skirt `length` long hangs in on a person: `at(p)` is (how far off the path between the legs, t, round)."""

    def __init__(self, person, length, wind=1.0, follow=.9, narrow=.2):
        length = length * LEGS                                                   # as long on shorter legs as on the lean man's
        self.me, self.length, self.wind, self.follow, self.narrow = person, length, wind, follow, narrow
        b, pose = person.b, person.b.pose
        L = person.legs
        self.H, self.K, self.A = ({s: np.array(L[s][i], float) for s in SIDES} for i in (2, 1, 0))
        m = np.array(b.own['hips'].m)
        self.right, self.ahead = m[:, 0], m[:, 1]
        self.hipz = (self.H[1][2] + self.H[-1][2]) / 2
        drop = lambda a, z: min((a[s][2] - z[s][2]) / max(exact.length(a[s] - z[s]), 1e-9) for s in SIDES)
        self.low = drop(self.H, self.K) < .45 or length > 10.6 * LEGS and drop(self.K, self.A) < .2
        self.wave = pose.wind
        self.hem = max(self.hipz - length, .35)
        self.last = (None, None)

    def at(self, p):
        if self.last[0] is not p:
            o = self.me.own(p)
            self.last = (p, self._along(o) if self.low else self._hang(o))
        return self.last[1]

    def lap(self, p):
        """Low: how far from the middle of what the two legs hold up, and how far out of it: whole over the knees, where `round` is not."""
        self.at(p)
        return self.xy

    # ---- upright: at each height, the line between the two legs there
    def _hang(self, o):
        u, v, z = o[..., 0], o[..., 1], o[..., 2]
        t = (self.hipz - z) / max(self.hipz - self.hem, 1e-6)
        tc = clamp(t)
        ends = []
        for s in SIDES:
            line = np.array((self.A[s], self.K[s], self.H[s]))
            i = np.argsort(line[:, 2])
            ends.append((exact.interp(z, line[i, 2], line[i, 0]), exact.interp(z, line[i, 2], line[i, 1])))
        m0 = (self.H[1] + self.H[-1]) / 2
        mu, mv = m0[0] + ((ends[0][0] + ends[1][0]) / 2 - m0[0]) * .8, m0[1] + ((ends[0][1] + ends[1][1]) / 2 - m0[1]) * .6
        mu, mv = mu + self.wave[0] * tc * tc * self.wind, mv + self.wave[1] * tc * tc * self.wind
        f = 1 + (self.follow - 1) * tc
        cu, cv = (ends[0][0] - ends[1][0]) / 2 * f * (1 - self.narrow * tc), (ends[0][1] - ends[1][1]) / 2 * f
        return self._round(u - mu, v - mv, cu, cv, self.right[:2], self.ahead[:2], t)

    def _round(self, x, y, cx, cy, right, ahead, t):
        """Off the line from -c to c in a plane, and round it: even along the edge of a band about that line, 0 the way they face."""
        c = exact.hypot(cx, cy)
        ex, ey = np.where(c > 1e-6, cx / np.maximum(c, 1e-9), right[0]), np.where(c > 1e-6, cy / np.maximum(c, 1e-9), right[1])
        a, b = x * ex + y * ey, -x * ey + y * ex
        d = exact.hypot(a - np.clip(a, -c, c), b)
        R = 3.2
        s = np.where(a > c, R * exact.angle(np.abs(b), np.maximum(a - c, 1e-9)), np.where(a < -c, R * np.pi / 2 + 2 * c + R * exact.angle(np.maximum(-a - c, 0), np.abs(b) + 1e-9), R * np.pi / 2 + c - a)) * np.where(b < 0, -1, 1)
        va, vb = ahead[0] * ex + ahead[1] * ey, -ahead[0] * ey + ahead[1] * ex
        n = np.maximum(exact.hypot(va, vb), 1e-9)
        va, vb = va / n, vb / n
        flat = np.abs(va) * R <= c * np.abs(vb)
        turn = exact.arcsin(np.clip(np.abs(vb), 0, 1)) + exact.arcsin(np.clip(c * np.abs(vb) / R, 0, 1))
        s0 = np.where(flat, R * np.pi / 2 + c - R * va / np.maximum(np.abs(vb), 1e-9), np.where(va > 0, R * turn, R * np.pi + 2 * c - R * turn)) * np.where(vb < 0, -1, 1)
        whole = 2 * np.pi * R + 4 * c
        return d, t, np.mod((s - s0) / whole * 2 * np.pi + np.pi, 2 * np.pi) - np.pi

    # ---- low: along the thighs, and along the shins for what is longer
    def _along(self, o):
        H, K, A = self.H, self.K, self.A
        thigh = {s: exact.length(K[s] - H[s]) for s in SIDES}
        out = []
        runs = [(H, K, 0.0, min(1.0, self.length / thigh[1]))]
        if self.length > thigh[1] + .4:
            f = (self.length - thigh[1]) / exact.length(A[1] - K[1])
            runs.append((K, {s: K[s] + (A[s] - K[s]) * f for s in SIDES}, thigh[1], 1.0))
        for i, (P, Q, start, whole) in enumerate(runs):
            last = i == len(runs) - 1
            Q = {s: P[s] + (Q[s] - P[s]) * whole for s in SIDES}
            a0, a1, b0, b1 = P[-1], Q[-1] - P[-1], P[1], Q[1] - P[1]
            m0, md = (a0 + b0) / 2, (a1 + b1) / 2
            t = clamp(exact.by(o - m0, md) / (exact.by(md, md)))
            for _ in range(3):
                a, b = a0 + t[..., None] * a1, b0 + t[..., None] * b1
                e = b - a
                h = clamp(exact.total((o - a) * e, -1) / np.maximum(exact.total(e * e, -1), 1e-9))
                S0, D = a0 + h[..., None] * (b0 - a0), a1 + h[..., None] * (b1 - a1)
                tu = exact.total((o - S0) * D, -1) / np.maximum(exact.total(D * D, -1), 1e-9)
                t = clamp(tu)
            a, b = a0 + t[..., None] * a1, b0 + t[..., None] * b1
            D_ = np.sqrt(exact.total(D * D, -1))
            w = D / np.maximum(D_, 1e-9)[..., None]
            e = b - a
            c = np.sqrt(exact.total(e * e, -1)) / 2
            e = e / np.maximum(2 * c, 1e-9)[..., None]
            up = np.cross(e, w)
            q = o - (a + b) / 2
            x, y = exact.total(q * e, -1), exact.total(q * up, -1)
            d, _, r = self._round(x, y, c, 0 * c, (1.0, 0.0), (0 * c, 0 * c + 1), t)      # ahead is the middle of what the two legs hold up, however they tilt it
            past = np.maximum(tu - 1, 0) * D_ if last else 0 * tu
            along = (start + t * D_ + past) / self.length
            q_ = o - (S0 + t[..., None] * D)
            out.append((np.sqrt(exact.total(q_ * q_, -1)), along, r, x, y))
        if len(out) == 1:
            self.xy = out[0][3:]
            return out[0][:3]
        (d0, t0, r0, x0, y0), (d1, t1, r1, x1, y1) = out
        k = ramp(d0 - d1, -1.0, 1.0)                                                # over the knee from one run to the other, no step in it
        self.xy = x0 + (x1 - x0) * k, y0 + (y1 - y0) * k
        turn = np.mod(r1 - r0 + np.pi, 2 * np.pi) - np.pi
        return smin(d0, d1, 1.5), t0 + (t1 - t0) * k, np.mod(r0 + turn * k + np.pi, 2 * np.pi) - np.pi

    def cut(self, p, t, ragged=0.0, top=22.8):
        """Past the hem, over the waist or in the ground."""
        z = self.me.own(p)[..., 2]
        hem = (t - 1) * (self.length if self.low else self.hipz - self.hem) + ragged
        return np.maximum(np.maximum(hem, self.me.q('hips', p)[..., 2] - top - 40 * clamp(t - .05)), .06 - z)      # a knee may be drawn up past the waist


def hang(self, layer, name, mat, length, r, n=11, deep=(.10, .62), seed=1.0, gather=.0, top=22.8, over=.5, ragged=.22, group=None, blend=1.2, wind=1.0, follow=.9, narrow=.2, open_=None, extra=None, sheet=0, low_=None):
    """A skirt of cloth: `r(t)` off the legs, `n` folds round it, `deep` at the hip and at the hem; `gather`, how deep it is gathered at
    the waist; `open_(t, round)`, over 0 where there is none; `extra(t, round)`, what stands out of it; `sheet`, how thick it is where it can be
    seen into: then it is cloth and no lump, and low its hem stays open for the legs to come out of; `low_(t, x, y)`, `open_` for someone low:
    `x` across from between the legs, `y` out of the lap."""
    S = Skirt(self, length, wind, follow, narrow)
    if self.b.own['chest'].m[2][2] < .3:                                             # someone on their back: it has fallen shut about their knees
        sheet = 0

    def off(p):
        """How far outside its cloth, before it is cut to length."""
        d, t, u = S.at(p)
        tc = clamp(t)
        w, k = pleat(u, n, seed)
        a = (deep[0] + (deep[1] - deep[0]) * tc * (2 - tc)) * FOLDK
        base = r(tc) * HEMK
        if S.low:                                                                # laid along the legs it falls flat, and its hem closes on them
            base = np.minimum(base, (2.75 - .45 * tc) * HEMK)
            base, a = (base + .25 * tc, a * .6) if sheet else (base * np.sqrt(clamp(1 - exact.sq(np.maximum(t - .84, 0) / .155))), a * .5 * ramp(t, 1.0, .8))
        rad = base - a * k * (1 - w)
        if gather:
            g, _ = pleat(u, 2 * n + 3, seed + 2, .25)
            rad = rad - gather * (1 - g) * exact.exp(-exact.sq(tc / .2))
        if extra is not None:
            rad = rad + extra(t, u)
        return d - rad, t, u, w

    def laid(p):
        d, t, u, w = off(p)
        if over is not None:
            for s in SIDES:
                d = smin(d, (self.thigh[s](self.q(f'thigh{s}', p)) if S.low and length < 12 else lower(s, p)) - over, 1.4)
        if sheet:                                                                # nor does the deepest fold go into the seat
            d = smin(d, self.trunk(p) - T1 - .06, .5)
        return d, t, u, w

    def lower(s, p):
        """A leg as the cloth lies on it: open cloth (`sheet`) lets a shin kicked up behind go, and does not wrap it."""
        whole = self.leg(s, p)
        if not sheet or S.low:
            return whole
        K, A = S.K[s], S.A[s]
        k = ramp((K[2] - A[2]) / max(exact.length(K - A), 1e-9), .84, .98)
        return whole if k >= 1 else whole * k + self.thigh[s](self.q(f'thigh{s}', p)) * (1 - k)
    S.laid = laid

    def body(p):
        d, t, u, w = laid(p)
        if sheet:
            d = np.maximum(d, -d - sheet)
        d = np.maximum(d, S.cut(p, t, ragged * (w - .5) + ragged * .8 * (hash1(np.floor(u * 9), 3.0) - .5), top))
        if S.low and low_ is not None:
            d = np.maximum(d, low_(t, *S.lap(p)))
        elif open_ is not None:
            d = np.maximum(d, open_(t, u))
        return d * .72
    self.add(layer, name, 'hips', body, mat, ((0, 0, 20.6), length + 7.0), group, blend, free=True)
    FIELD[self.parts[-1].name] = {'t': lambda q: S.at(q)[1], 'u': lambda q: S.at(q)[2], 'w': lambda q: pleat(S.at(q)[2], n, seed)[0], 'deep': lambda q: pleat(S.at(q)[2], n, seed)[1], 'in': lambda q: -off(q)[0], 'low': lambda q: np.full(q.shape[:-1], float(S.low))}
    return S


# ---- what the old pieces hang by: the same when standing, along the legs when their wearer is low
_SHEATH = Person.sheath


def sheath(self, p, hem, top, r, follow=.9, narrow=.25, folds=.2, waves=9, wind=1.0, wave0=.6, over=None, sheet=0):
    if self.legs[1][2][2] > 17.5 - DOWN_:
        return _SHEATH(self, p, hem * LEGS, top - DOWN_, r, follow, narrow, folds, waves, wind, wave0, over, sheet)      # `top` too is a place on the lean man
    kept = self.__dict__.setdefault('skirts', {})
    S = kept.get(hem)
    if S is None:
        S = kept[hem] = Skirt(self, HIP_Z - hem, wind, follow, narrow)
    d, t, u = S.at(p)
    tc = clamp(t)
    base = np.minimum(r(tc), 2.85 - .3 * tc + float(r(0.0)) - 2.75) * HEMK                       # what lies over another still does
    d = d - base - folds * tc * (np.abs(exact.cos(waves * u / 2 + wave0)) - .5)
    if over is not None:
        for s in SIDES:
            d = smin(d, (self.thigh[s](self.q(f'thigh{s}', p)) if S.low and S.length < 12 * LEGS else self.leg(s, p)) - over, 1.6)
    if sheet:
        d = smin(d, self.trunk(p) - .95, 1.0)                                    # nor is it inside the seat
        d = np.maximum(d, -d - sheet)
    return np.maximum(d, S.cut(p, t, 0.0, top)) * .75


Person.sheath = sheath


def about(q, kx=3.75, ky=2.6):
    """How far round a trunk, 0 ahead, plus to their left, as a skirt's is."""
    return exact.angle(-q[..., 0] / kx, (q[..., 1] + .2) / ky)


def grime(P, on, t, u, from_=.72, much=1.5, seed=3.0):
    """Dirt climbing from a hem: tongues of it, highest where the cloth drags."""
    k = u * 7.5
    n = P.noise(np.stack([k, 0 * k + seed, 0 * k], -1), 1.0, 5) * .7 + P.noise(np.stack([k * 2.3, t * 5, 0 * k + seed], -1), 1.0, 9) * .3
    n = np.where(P.field('low') > 0, P.fbm(.45, 5), n)                               # where the skirt is laid along the legs, by the place and not by the cloth: it lies still
    edge = from_ + (.5 - n) * .42
    P.dark(on & (t > edge), much * .6)
    P.dark(on & (t > edge + .15), much * .4)


def stitches(P, on, across, along, pitch=.75, up=1.2, w=.17):
    """A line of thread: `across` 0 on it, dashes `pitch` long down it."""
    P.light(on & (np.abs(across) < w) & (np.mod(along, pitch) < pitch * .56), up)


def patch(P, on, a, b, w, h, tone=.8, seam=1.5):
    """A patch `w` by `h` about (0, 0) in (a, b), sewn on by hand."""
    in_ = on & (np.abs(a) < w) & (np.abs(b) < h)
    rim = in_ & ((np.abs(np.abs(a) - w) < .24) | (np.abs(np.abs(b) - h) < .22))
    P.light(in_, tone)
    P.dark(rim, seam + tone)
    tick = on & ~in_ & (np.abs(a) < w + .34) & (np.abs(b) < h + .32) & (np.mod(a + b, .84) < .36)
    P.light(tick, .9)
    return in_


def folds(P, on, much=1.0, from_=.08):
    """The folds drawn as well as modelled: a dark crease down each valley and light along the ridge, both stronger toward the hem."""
    w, t = P.field('w', .5), P.field('t')
    soft = 1 - .6 * P.field('low') * ramp(t, .45, .8)                            # laid along the shins they are shallow
    k = clamp((t - from_) * 2.2) * much * soft
    P.dark(on & (t > .93) & (P.field('in') > .42), 2.6)                          # up inside it, past the hem
    P.shift -= np.where(on & (w < .10), 1.15 * soft, 0)
    P.shift -= np.where(on & (w >= .10) & (w < .34), .55 * k, 0)
    P.shift += np.where(on & (w > .86), .50 * k, 0)


def soft_ink(E, *parts, steps=look.CLOTH):
    """A crease of cloth against itself is a dark step and no line of ink: that is for where one thing ends and another begins."""
    fr, rgb = E.frame, E.img[..., :3].astype(int)
    line = np.array([int(marks.OUT[i:i + 2], 16) for i in (1, 3, 5)])
    own = fr.hit & np.isin(fr.part, [i for i, n in enumerate(fr.names) if n.split('#')[0] in parts])
    ink_ = (exact.total(np.abs(rgb - line), -1) == 0) & (E.img[..., 3] > 0)
    whole = np.pad(own, 1)
    inner = own & ink_
    for dy in (-1, 0, 1):
        for dx in (-1, 0, 1):
            inner &= whole[1 + dy:whole.shape[0] - 1 + dy, 1 + dx:whole.shape[1] - 1 + dx]
    ramp_ = np.array([[int(h[i:i + 2], 16) for i in (1, 3, 5)] for h in steps])
    lit = np.where(ink_ | ~own, np.nan, exact.total(rgb, -1) / 3.0)
    ys, xs = np.nonzero(inner)
    for y, x in zip(ys, xs):
        near = lit[max(y - 2, 0):y + 3, max(x - 2, 0):x + 3]
        near = near[np.isfinite(near)]
        v = exact.middle(near) if len(near) else 0
        E.img[y, x, :3] = ramp_[1 if v > exact.middle(ramp_[2:4]) else 0]


def shut(E, most=4, tone=look.CLOTH[0]):
    """Pinholes, where two edges of cloth all but meet: closed with its darkest."""
    a = E.img[..., 3] > 0
    H, W = a.shape
    seen = a.copy()
    for y, x in zip(*np.nonzero(~a)):
        if seen[y, x]:
            continue
        seen[y, x], todo, own, edge = True, [(y, x)], [], False
        while todo:
            q = todo.pop()
            own.append(q)
            for n in ((q[0] - 1, q[1]), (q[0] + 1, q[1]), (q[0], q[1] - 1), (q[0], q[1] + 1)):
                if not (0 <= n[0] < H and 0 <= n[1] < W):
                    edge = True
                elif not seen[n]:
                    seen[n] = True
                    todo.append(n)
        if not edge and len(own) <= most:
            for q in own:
                E.img[q] = [int(tone[i:i + 2], 16) for i in (1, 3, 5)] + [255]
                E.nrm[q] = E.nrm[q[0], q[1] - 1]


def on_face(E, parts, x, z, ahead=True, slack=.4):
    """The texel of a garment's front (or its back) that lies nearest a place on it, or None where that is out of sight."""
    fr = E.frame
    y = fr.rest[..., 1]
    m = fr.hit & np.isin(fr.part, [i for i, n in enumerate(fr.names) if n.split('#')[0] in parts]) & (y > .3 if ahead else y < -.3)
    if not m.any():
        return None
    d = np.where(m, exact.hypot(fr.rest[..., 0] - x, fr.rest[..., 2] - z), 99)
    j = np.unravel_index(int(np.argmin(d)), d.shape)
    return (float(j[1]), float(j[0])) if d[j] < slack else None


def by_the_neck(self, neck, layer='trunk'):
    """A garment is cut by the neck that stands in it: no far rim of a collar lies across a throat."""
    self.add(layer, 'k neck', 'chest', lambda q: neck(q), 'skin', ((0, 0, 34.7), 3.4))
    return self


def round_waist(self, S, off, r0, k=1.0):
    """How far outside a garment's waist, its folds left out: what a belt or a cord lies on, whole all the way round, on any body."""
    return lambda p: smin(self.trunk(p) - off, S.at(p)[0] - r0 * HEMK, k)
