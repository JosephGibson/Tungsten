"""Half a cape: slung from the left shoulder across the back to just past the spine, in long folds to the back of the knee, its border a step darker and
its lining darker still where it blows open; its top turned down in a band."""
import exact
from lib_cloth import *
FOLDS = (12, .55, .34)                                                      # how many to a full turn, where they start, how unlike
TOP, LONG = 33.2, 20.6


def hung(m, q):
    """Where a point is on the cape of someone upright: below the shoulder blades it hangs straight down, nearly, however far they bend: it lies on their seat. `m` the chest's own axes."""
    lean = float(exact.angle(-m[2][1], m[2][2]))
    if not .12 < lean < 1.1:
        return q
    y0, z0 = -3.5, 31.0
    a = .48 * lean * ramp(q[..., 2], z0, z0 - 4.5)
    y, z = q[..., 1] - y0, q[..., 2] - z0
    return np.stack([q[..., 0], y0 + y * exact.cos(a) + z * exact.sin(a), z0 - y * exact.sin(a) + z * exact.cos(a)], -1)


def sheet_(self, q):
    """(off the cloth, how far down it, round from the spine, plus to their left, 1 on a ridge to 0 in a valley)."""
    x, y, z = q[..., 0], q[..., 1] + .4, q[..., 2]
    t = clamp((TOP - z) / LONG)
    w = exact.angle(-x / 1.25, -y)
    g, k = pleat(w, *FOLDS)
    rx, ry = 5.35 + 1.80 * exact.raised(t, .8), 3.30 + 2.05 * exact.raised(t, .55)                      # off the shoulder blades, then straight down
    fall = (exact.hypot(x / rx, y / ry) - 1) * np.minimum(rx, ry) * .95
    over = shoulders(self, q, .55, 1.62) - .80
    m = ramp(z, 29.0, 31.6)
    return fall + (over - fall) * m + (.20 + .95 * exact.raised(t, .8)) * k * (1 - g) * (1 - .8 * m), t, w, g


edge_ = lambda t, w: np.maximum(-.24 - .36 * t - w, w - (2.05 - .55 * t))    # past it on either side
hem_ = lambda w, g: 12.5 + .75 * exact.raised(np.maximum(w, 0), 1.4) - .55 * g            # shorter where it comes round to the arm, a tongue to every fold


def cape_(self, L, only=None):
    """The cape in layer `L`; `only(round it, up)`: where alone it is wanted, over 0."""
    self.parts.clear()
    self.add('core', 'k trunk', 'chest', lambda p: self.trunk(p) - T1, 'cloth', ((0, 0, 26.5), 9.8), free=True)
    self.add('core', 'k neck', 'chest', lambda q: S.neck_of(q), 'flesh', ((0, 0, 34.7), 3.4))
    m = np.array(self.b.seg['chest'].m)
    kept = lambda d, w, z: d if only is None else np.maximum(d, -only(w, z) * 2.4)

    def cloth(q):
        q = hung(m, q)
        d, t, w, g = sheet_(self, q)
        return kept(np.maximum(np.maximum(np.abs(d) - .32, edge_(t, w) * 4.4), np.maximum(hem_(w, g) - q[..., 2], q[..., 2] - 33.6)), w, q[..., 2]) * .60
    self.add(L, 'hc_sheet', 'chest', cloth, 'cloth', ((-1.6, -2.2, 23.0), 13.6))

    # the band turned down over its top edge, from past the spine to the ridge of the shoulder
    def band(q):
        x, y, z = q[..., 0], q[..., 1] + .4, q[..., 2]
        w = exact.angle(-x / 1.25, -y)
        d = shoulders(self, q, .55, 1.62) - 1.22
        deep = 31.15 + .75 * exact.sq(np.abs(exact.sin(w)))
        return kept(np.maximum(np.maximum(np.abs(d) - .40, np.maximum(-.30 - w, w - 2.05) * 4.0), np.maximum(deep - 1.05 * ramp(np.abs(w - 1.45), .9, .2) - z, z - 34.4)), w, z) * .62
    self.add(L, 'hc_band', 'chest', band, 'cloth', ((-2.7, -.9, 32.2), 6.2))
    return self


@draws(Person, 'halfcape')
def halfcape(self):
    return cape_(self, 'halfcape')


@draws(Person, 'halfcape_front')
def halfcape_front(self):
    """What of it comes forward over the left shoulder: everything on a back is drawn under the body, so from before the cape hung on nothing. Nobody has it in plate."""
    if self.facing not in ('s', 'se') or getattr(self, 'turn', 'level') == 'lying':
        self.parts.clear()
        return self
    return cape_(self, 'halfcape_front', lambda w, z: np.minimum(w - 1.02, z - 25.5))


adds('chest', 'halfcape_front')


@paints('hc_sheet', 'hc_band')
def _(P):
    s, r = P.on('hc_sheet'), P.on('hc_band')
    q = hung(np.array(P.frame.bones.seg['chest'].m), np.where(s[..., None], P.r, 1.0))
    x, y, z = q[..., 0], q[..., 1] + .4, q[..., 2]
    t = clamp((TOP - z) / LONG)
    w = exact.angle(-x / 1.25, -y)
    g, _ = pleat(w, *FOLDS)
    way = np.stack([-exact.sin(w), -exact.cos(w), 0 * w], -1)
    inside = s & (exact.total(P.n * way, -1) < -.15)
    out = s & ~inside
    f = ramp(t, .04, .34)
    P.shift += np.where(s, (P.fbm(.35, 3) - .5) * .4, 0)
    P.dark(out & (g < .13), 1.0 + .6 * f)
    P.shift -= np.where(out & (g >= .13) & (g < .40), .65 * f, 0)
    P.shift += np.where(out & (g > .84), .6 * f, 0)
    P.dark(inside, 1.7)                                                         # its lining
    P.dark(inside & (g > .80), .7)
    rim = np.minimum(-edge_(t, w) * (4.6 + 1.4 * t), z - hem_(w, g))
    P.dark(out & (rim > .36) & (rim < 1.30), .9)                                # the border
    P.light(out & (rim <= .36), .6)
    P.light(out & (rim >= 1.30) & (rim < 1.62), .5)
    P.light(r & (P.z > 33.0), .5)
    P.dark(r & (np.mod(exact.angle(-P.x / 1.25, -P.y - .4) * 5.4, 1.0) < .16), .8)
