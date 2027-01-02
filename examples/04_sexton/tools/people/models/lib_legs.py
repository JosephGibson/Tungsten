"""What the iron of legs and ribs shares: places measured down a shin's own bone, and how plate and rods are worn."""
from hook import *
from cut import *
import exact
import marks

# a graft's metal in four: a rod kept bright by what it runs in, what the ground rubs, plate, and what lies in shadow; all grey, for the metal's dye
made(lg_bright=M(METAL, 3.3, 5.0, .02, 2.0, gloss=1.0), lg_plate=M(METAL, 1.6, 4.4, .04, 1.5, gloss=.8), lg_mid=M(METAL, .9, 3.6, .06, 1.5, gloss=.8), lg_dark=M(METAL, .3, 2.5, .05, 1.5, gloss=.5))

# leather and rust on that metal, pale enough to come through a dye as dark as iron's as themselves
made(lg_thong=M(('#2b1f16', '#4b3626', '#745641', '#9c7a5d', '#c3a07f', '#dfc2a2'), 1.2, 4.6, .06, 1.3, gloss=.15), lg_stain=M(('#482a1a', '#74452b', '#9c6641', '#bb8a60'), .5, 2.7, .10, 1.4))

# and undyed, for iron worn over trouser and boot; its rust is brown, so that it is not taken for blood
RUSTY = ('#2e1a12', '#4a2a1a', '#6b3f24', '#8a5832')
made(lg_steel=M(SOOT, 3.6, 6.4, .03, 2.0, gloss=.8), lg_iron=M(SOOT, 1.5, 4.9, .06, 1.5, gloss=.8), lg_shell=M(SOOT, 2.3, 5.9, .05, 1.6, gloss=.9), lg_hide=M(SOOT, .9, 3.3, .05, 1.4, gloss=.2),
     lg_rust=M(RUSTY, .2, 2.5, .10, 1.8), lg_lead=M(SOOT, 4.2, 6.6, .0, 2.0, gloss=.5))


def shin_place(s):
    """`at(t, out, ahead)`: a rest point `t` down the shin, 0 the knee's middle and 1 the ankle's, so far to the outside and so far ahead of the bone."""
    k, a = KNEE[s], ANKLE[s]
    d = unit(minus(a, k))
    f = unit(minus(Y, times(d, inner(Y, d))))
    return lambda t, out=0.0, ahead=0.0: plus(plus(mix(k, a, t), times(X, out * s)), times(f, ahead))


def across(c, half, r):
    """A pin through `c` from side to side."""
    return sdf.cylinder(plus(c, (-half, 0, 0)), plus(c, (half, 0, 0)), r, .04)


def oval(ways, rx, ry):
    """A flat bar with its edges rolled, along the points `ways`, all but upright: `rx` half as thick from side to side, `ry` half as wide fore and aft."""
    w = [np.array(v, float) for v in ways]

    def dist(q):
        best = None
        for a, b in zip(w, w[1:]):
            ab, v = b - a, q - a
            t = (exact.by(v, ab)) / (exact.by(ab, ab))
            c = v - clamp(t)[..., None] * ab
            d = np.maximum((np.sqrt(exact.sq(c[..., 0] / rx) + exact.sq(c[..., 1] / ry)) - 1) * min(rx, ry), (np.abs(t - .5) - .5) * ln(ab) - .02)
            best = d if best is None else np.minimum(best, d)
        return best * .9
    return dist


def leaf(points, wide, thick, n=6):
    """A flat spring bent along `points` in the plane a knee bends in: `wide` to either side of the bone, `thick` to either side of the bend."""
    w = [np.array(v, float) for v in points]
    ext, way = [2 * w[0] - w[1]] + w + [2 * w[-1] - w[-2]], []
    for i in range(len(w) - 1):
        p0, p1, p2, p3 = ext[i:i + 4]
        for t in np.linspace(0, 1, n + 1)[(1 if i else 0):]:
            way.append(.5 * ((2 * p1) + (p2 - p0) * t + (2 * p0 - 5 * p1 + 4 * p2 - p3) * t * t + (3 * p1 - p0 - 3 * p2 + p3) * exact.cube(t)))
    way = np.array(way)

    def dist(q):
        best, off = None, 0.0
        for a, b in zip(way, way[1:]):
            ab, v = b[1:] - a[1:], q[..., 1:] - a[1:]
            t = clamp((exact.by(v, ab)) / (exact.by(ab, ab)))
            d = ln(v - t[..., None] * ab)
            x = q[..., 0] - a[0] - t * (b[0] - a[0])
            off = x if best is None else np.where(d < best, x, off)
            best = d if best is None else np.minimum(best, d)
        r = thick * .85                                                    # its edges rolled, so that the lit one is drawn lit
        u, v = np.maximum(np.abs(off) - wide + r, 0), np.maximum(best - thick + r, 0)
        return (exact.hypot(u, v) - r) * .95
    return dist


def worn(P, on, edge=1.2, rub=.8, soot=.9, seed=23, grain=.5, patch=.5):
    """Iron somebody has had for years: rubbed bright along an edge and toward the light, soot in patches, darker at its foot."""
    out_, in_ = marks.facets(P.frame, on)
    any_, lit_ = marks.rims(P.frame.part, on)
    P.light(out_, edge)
    P.dark(in_, edge)
    P.light(lit_ & ~out_, rub)
    P.dark(any_ & ~lit_ & ~out_, .4)
    P.shift += np.where(on, (P.fbm(.7, 9) - .5) * grain, 0)
    P.dark(on & ~out_ & (P.fbm(patch, seed) > .60), soot)


def tidy(E, times_=4):
    """Before anything is stamped: a texel unlike all eight round it, left by the ink that was drawn last, takes their commonest colour, and one
    with nothing but ink round it goes to the ink. One after another, so that two side by side do not trade colours."""
    ink_ = int(look.OUT[1:7], 16)
    a = E.img.astype(np.int32)
    q = np.pad(np.where(a[..., 3] > 0, (a[..., 0] << 16) | (a[..., 1] << 8) | a[..., 2], -1), 1, constant_values=-1)
    for _ in range(times_):
        c = q[1:-1, 1:-1]
        nb = np.stack([q[1 + dy:q.shape[0] - 1 + dy, 1 + dx:q.shape[1] - 1 + dx] for dy in (-1, 0, 1) for dx in (-1, 0, 1) if dy or dx])
        lone = np.argwhere((c >= 0) & (c != ink_) & ~E.glow & ~(nb == c).any(0))
        if not len(lone):
            return
        for y, x in lone:
            box = q[y:y + 3, x:x + 3].ravel().tolist()
            own = box.pop(4)
            if own in box:
                continue
            v = [k for k in box if k >= 0 and k != ink_]
            k = max(sorted(set(v)), key=v.count) if v else ink_
            q[y + 1, x + 1] = k
            E.img[y, x, :3] = k >> 16, k >> 8 & 255, k & 255
            if not v:
                E.nrm[y, x, :3] = 128, 128, 255
