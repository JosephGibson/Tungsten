"""A short cape: pleated into a standing collar, open down the front, held at the throat by a clasp, its folds deepening to a hem cut in tongues."""
import exact
from lib_cloth import *
FOLDS = (12, 1.15, .30)                                                    # how many round it, where they start, how unlike
gap_ = lambda z: .10 + .30 * exact.raised(np.maximum(33.0 - z, 0), .92)                 # how far either side of the middle it stands open


def hem_(u):
    """How low its edge is: a tongue to every fold, longer behind."""
    g, _ = pleat(u, *FOLDS)
    return 26.75 - .35 * (1 - exact.cos(u)) - .75 * g


def shell_(self, q):
    u = round_the_neck(q)
    t = clamp((33.6 - q[..., 2]) / 7.2)
    g, k = pleat(u, *FOLDS)
    return shoulders(self, q, .80, 1.62) - (.58 + .95 * exact.raised(t, 1.2) + .50 * t * exact.sq(exact.sin(u))) + .62 * k * (1 - g) * ramp(t, .10, .85), u, t, g, k


@draws(Person, 'cape')
def cape(self):
    self.parts.clear()
    self.add('core', 'k trunk', 'chest', lambda p: self.trunk(p) - T1, 'cloth', ((0, 0, 26.5), 9.8), free=True)
    self.add('core', 'k neck', 'chest', lambda q: S.neck_of(q), 'flesh', ((0, 0, 34.7), 3.4))
    L = 'cape'

    def shell(q):
        d, u, t, g, k = shell_(self, q)
        z = q[..., 2]
        open_ = np.where(q[..., 1] > 0, gap_(z) - np.abs(q[..., 0] + .12), -9)
        return np.maximum(np.maximum(np.maximum(d, -d - .62), hem_(u) - z), np.maximum(z - 34.0, open_)) * .68
    self.add(L, 'ca_shell', 'chest', shell, 'cloth', ((0, -.3, 30.2), 9.4))

    def collar(q):
        x, y, z = q[..., 0], q[..., 1] + .35, q[..., 2]
        t = clamp((z - 32.8) / 2.8)
        r = exact.hypot(x, y * .96)
        ring = np.abs(r - (2.62 - .30 * t)) - .30
        top = 35.35 - .75 * exact.cos(exact.angle(x, y))
        return np.maximum(np.maximum(ring, np.maximum(32.6 - z, z - top)), np.where(y > 0, .55 + .10 * (35 - z) - np.abs(x), -9)) * .8
    self.add(L, 'ca_collar', 'chest', collar, 'cloth', ((0, -.35, 34.0), 3.6))
    y = [v for v in np.linspace(6, 1.5, 200) if shell_(self, np.array([[.9, v, 32.2]]))[0][0] <= 0]
    self.pin = float(y[0]) if y else 3.2
    for s in SIDES:
        c = (.98 * s - .12, self.pin, 32.2)
        self.add(L, 'ca_pin', 'chest', sdf.cylinder(plus(c, (0, -.35, -.1)), plus(c, (0, .32, .1)), .66, .08), 'steel', (c, .9))
    self.add(L, 'ca_pin', 'chest', sdf.capsule((-.98, self.pin + .1, 32.2), (.80, self.pin + .1, 32.2), .24), 'steel', ((-.1, self.pin, 32.2), 1.3))
    return self


@paints('ca_shell', 'ca_collar', 'ca_pin')
def _(P):
    c, k_ = P.on('ca_shell'), P.on('ca_collar')
    u, z = round_the_neck(P.r), P.z
    t = clamp((33.6 - z) / 7.2)
    g, k = pleat(u, *FOLDS)
    f = ramp(t, .08, .45)
    P.shift += np.where(c, (P.fbm(.4, 3) - .5) * .4, 0)
    P.dark(c & (g < .15) & (f > .15), 1.5)
    P.shift -= np.where(c & (g >= .15) & (g < .40), .7 * f, 0)
    P.shift += np.where(c & (g > .84), .6 * f, 0)
    lo = hem_(u)
    P.light(c & (z - lo < .30), .7)                                            # its cut edge, worn pale
    P.dark(c & (z - lo > .42) & (z - lo < .74) & (np.mod(u * 6.5, 1.0) < .6), 1.2)          # and the thread above it
    front = c & (P.y > 0) & (np.abs(P.x + .12) - gap_(z) < .34)
    P.light(front, .8)
    P.dark(k_ & (P.z < 33.2), 1.0)
    P.light(k_ & (P.z > 34.9), .6)
    P.light(P.on('ca_pin') & (P.z > 31.95), 1.0)
    P.dark(P.on('ca_pin') & (P.z < 31.95), 1.2)
