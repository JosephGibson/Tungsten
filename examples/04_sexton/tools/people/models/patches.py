"""A rope wound twice round the waist for want of a belt, and two patches of other people's cloth sewn on below it with big stitches."""
import exact
from lib_small import *

ROPE, OFF = ('#241f17', '#3d3424', '#5e5238', '#837354', '#a5946f', '#c4b8a0'), .95
KNOT = .07                                                                        # how far round to their right of the middle the rope is tied
AT = {'hip': (.68, 19.9), 'low': (-.42, 17.0)}                                     # how far round, and how high


@draws(Person, 'patches')
def patches(self):
    self.parts.clear()
    self.add('under', 'u trunk', 'chest', lambda p: self.trunk(p) - .3, 'cloth', ((0, 0, 26.5), 9.8), free=True)
    skirt = lambda p: self.sheath(p, 9.0, 22.5 + DOWN_, lambda t: 1.65 + .75 * t, over=.6)
    self.skin = skin = lambda p: np.minimum(self.trunk(p), skirt(p))
    box = lambda p: np.maximum(13.0 - self.q('hips', p)[..., 2], self.q('hips', p)[..., 2] - 26.0)
    self.add('patches', 'pt_skin', 'hips', lambda p: np.maximum(skin(p) - .45, box(p)) * .9, 'dark', ((0, 0, 19.6), 9.5), free=True)
    th = np.linspace(-np.pi, np.pi, 180)
    ring = lambda z: settle(self, where_(self, 'hips', np.stack([5 * exact.sin(th), 5 * exact.cos(th), z], -1)), OFF, 24)
    self.winds = [ring(24.05 + .12 * exact.cos(th - KNOT)), ring(23.05 - .32 * exact.sq(exact.sin((th - KNOT) / 2)))]
    self.outs = [out_of(self, w) for w in self.winds]
    self.knot = settle(self, where_(self, 'hips', (5 * exact.sin(KNOT), 5 * exact.cos(KNOT), 23.5)), OFF + .2, 24)[0]
    m = np.array(self.b.seg['hips'].m)
    self.ends = [fall(self, self.knot + m[:, 0] * x - m[:, 2] * .5, long, OFF, skin=skin) for x, long in ((.4, 2.6), (-.4, 3.7))]
    self.at = {k: settle(self, where_(self, 'hips', (6 * exact.sin(a), 6 * exact.cos(a), z)), .55, 30, skin)[0] for k, (a, z) in AT.items()}
    return self


adds('belt', 'patches')
SACK, GREY = ('#574229', '#7d6241', '#9c7f57'), ('#474c4e', '#6b7171', '#8a8f8c')  # sacking, and a grey that was blue once
WIDE = {'hip': ('llllllllll', 'lppppppppp', 'lppppppppp', 'lppdddddpp', 'lppppppppp', 'pppppppppd', 'ppdddddppd', 'pppppppppd', 'ppppppppdd', '.ppppppddd', '.ddddddddd'),
        'low': ('.lllllllll', '.lpppppppp', 'llpppppppp', 'lppppppppd', 'lppppdddpd', 'pppppppppd', 'pppppppppd', 'ppdddppppd', 'pppppppppd', 'ppppppppdd', 'ddddddddd.')}
TIGHT = {'hip': ('llllll', 'lppppp', 'lppppp', 'lpdddp', 'lppppp', 'pppppd', 'pdddpd', 'pppppd', 'ppppdd', '.pppdd', '.ddddd'),
         'low': ('.lllll', '.lpppp', 'llpppp', 'lppppd', 'lppddd', 'pppppd', 'pppppd', 'pdddpd', 'pppppd', 'ppppdd', 'ddddd.')}
TUFT = ('hmh', 'hmh', 'h.h')
KNOTTED = ('.mhh..', 'mhhmdh', 'hhmdhh', 'hmdhhm', '.dhhm.')


def sewn(T, O, U, V, w, h, colour):
    """The same stitches round a patch that lies anyhow: over each side of it that is not too close to the one across."""
    laid = lambda x, y: 0 <= y < T.h and 0 <= x < T.w and T.on[y, x]
    for A, along, B, across in ((U, w, V, h), (V, h, U, w)):
        for far, way in ((0, -B), (across, B)):
            see = T.at(O + way) - T.at(O)
            axis = int(np.argmax(np.abs(see)))
            step = np.eye(2, dtype=int)[axis] * int(np.sign(see[axis]))
            if abs(see[axis]) * across < 5:
                continue
            n = int(ln(T.at(O + A * along) - T.at(O)) / 4)
            for i in range(n):
                P = O + A * along * (i + .5) / n + B * far
                x, y = np.floor(T.at(P)).astype(int) - 3 * step
                for _ in range(6):                                                # out to the last texel of it
                    if laid(x, y) and not laid(x + step[0], y + step[1]):
                        T.sew(x, y, *step, colour, P, 1.2, 1 if exact.total(step) < 0 else -1)
                        break
                    x, y = x + step[0], y + step[1]


@ends('patches')
def _(E):
    T, s, lie = Lay(E), E.s, E.name == 'lying'
    for k in (1, 0):
        out, up = exact.by(s.outs[k], TOWARD_), s.outs[k][:, 2]
        rope(T, s.winds[k], ROPE, keep=lambda i: out[i] > .02 and not (lie and up[i] < -.35), start=k)   # what they lie on is not seen
    turn = lambda a: E.seen('hips', (exact.sin(a), exact.cos(a), 0)) if not lie else 0
    legend = lambda c: dict(l=c[2], p=c[1], d=c[0])
    for k, c, thread_ in (('low', GREY, ROPE[5]), ('hip', SACK, ROPE[5])):
        P, see = s.at[k], turn(AT[k][0])
        if see > .28:
            rows = (WIDE if see > .66 else TIGHT)[k]
            w, h = max(map(len, rows)), len(rows)
            x0, y0 = T.stamp(T.at(P), rows, legend(c), P, slack=1.5)
            dim = ROPE[4]
            for i in range(2, w - 1, 3 if w < 8 else 4):
                T.sew(x0 + i, y0, 0, -1, thread_, P, 1.5, 1)
                T.sew(x0 + i, y0 + h - 1, 0, 1, dim, P, 1.5, -1)
            for j in range(3, h - 2, 4):
                T.sew(x0, y0 + j, -1, 0, thread_, P, 1.5, -1)
                T.sew(x0 + w - 1, y0 + j, 1, 0, dim, P, 1.5, 1)
        elif lie:
            N = out_of(s, P, s.skin)[0]
            V = -np.array(s.b.seg['hips'].m)[:, 2]
            V = (V - N * (exact.by(V, N))) / exact.length(V - N * (exact.by(V, N)))
            U, w, h, rows = np.cross(N, V), 2.9, 3.6, WIDE[k]
            if exact.by(N, TOWARD_) > .15:
                O = P - U * w / 2 - V * h / 2
                flat(T, O, U, V, w, h, lambda a, b: legend(c).get(rows[int(b / h * len(rows))][int(a / w * len(rows[0]))]), slack=1.2)
                sewn(T, O, U, V, w, h, thread_)
    tie = dict(h=ROPE[5], m=ROPE[4], d=ROPE[1])
    if exact.by(s.outs[0][int((KNOT + np.pi) / (2 * np.pi) * 179)], TOWARD_) > .1:
        for e in s.ends:
            rope(T, e, ROPE, slack=1.5)
            T.stamp(T.at(e[-1]) + (.5, 1), TUFT, tie, e[-1], slack=1.5, heavy=True)
        T.stamp(T.at(s.knot), KNOTTED, tie, s.knot, slack=1.5, heavy=True)
    T.inked()
