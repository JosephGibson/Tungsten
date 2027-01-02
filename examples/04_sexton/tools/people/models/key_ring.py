"""A gaoler's keys at the right hip, five on a brass ring as wide as a palm, and behind the hip a pair of irons on their chain."""
import exact
from lib_load import *

AT, BACK = 40, 152                                                              # how far round the keys hang, and the irons
# five keys, the ones behind first: where on the ring its bow hangs and where its tip is (texels from the ring's middle, seen square), its metal, which way its teeth point, how many, how wide its bow
FAN = ((5, 2, 9, 9, IRON_, 1, 2, 3), (-4, 3, -7, 10, RUSTY, -1, 2, 3), (3, 4, 6, 13, STEEL, 1, 2, 3), (1, 5, 2, 15, IRON_, 1, 2, 3), (-2, 4, -3, 17, BRASSY, -1, 3, 4))


@draws(Person, 'keys')
def keys(self):
    L = 'keys'
    self.hook, self.way = round_hips(self, AT, BELT_Z, .35)
    self.flat = lying(self)
    world = lambda name, fn, mat, m, r: self.parts.append(Part(L, f'{name}#{len(self.parts)}', fn, mat, None, 0.0, (tuple(m), r), None))
    if self.flat:                                                                   # slid off to the ground beside them, and spread toward their feet
        c, out = round_hips(self, 90, BELT_Z - 6.5, 2.4)
        c[2] = .3
        legs = -np.array(self.b.seg['hips'].m)[:, 2] * (1, 1, 0)
        side = np.cross(legs := legs / exact.length(legs), (0, 0, 1.0))
        side = side if exact.by(side, out) > 0 else -side
        world('ke_ring', sdf.torus(tuple(c), (0, 0, 1.0), 1.55, .17), 'gilt', c, 1.8)
        for k, (mat, n) in enumerate((('iron', 2.7), ('steel', 3.3), ('gilt', 3.7), ('steel', 3.3), ('rusted', 2.8))):
            a = math.radians(-58 + 34 * k + 40)
            d = legs * math.cos(a) + side * math.sin(a)
            p, q, b = c + d * 1.3 + (0, 0, .15), c + d * (1.6 + n) + (0, 0, .1), c + d * 1.9 + (0, 0, .15)
            across = (legs * -math.sin(a) + side * math.cos(a)) * (1 if k > 1 else -1)
            world('ke_key', sdf.torus(tuple(b), (0, 0, 1.0), .42, .16), mat, b, .7)
            world('ke_key', sdf.capsule(tuple(b + d * .4), tuple(q), .15), mat, (p + q) / 2, n * .6 + .4)
            for t in (.1, .85):
                w = q - d * t
                world('ke_key', sdf.capsule(tuple(w), tuple(w + across * .8), .15), mat, w + across * .4, .7)
        world('ke_loop', sdf.sphere(tuple(self.hook), 1.0), 'strap', self.hook, 1.1)
        return self
    self.ring = hung(self, self.hook, self.way, BELT_Z - 2.9, .5)
    tip = hung(self, self.hook, self.way, BELT_Z - 8, .5)
    world('ke_ring', sdf.torus(tuple(self.ring), tuple(self.way), 1.5, .3), 'brass', self.ring, 1.9)
    world('ke_key', sdf.capsule(tuple(self.ring), tuple(tip), 1.4), 'steel', (self.ring + tip) / 2, 4.2)
    self.peg, self.aft = round_hips(self, BACK, BELT_Z - .3, .4)
    low = hung(self, self.peg, self.aft, BELT_Z - 6.4, .5)
    world('ke_irons', sdf.capsule(tuple(self.peg), tuple(low), 1.2), 'iron', (self.peg + low) / 2, 4.6)
    self.irons = low
    return self


@ends('keys')
def _(E):
    T, s = Lay(E), E.s
    if s.flat:
        T.take('ke_ring', 'ke_key', 'ke_loop')
        T.inked()
        return
    T.near[np.isin(T.names, ('ke_ring', 'ke_key', 'ke_irons'))] = -1e9
    irons(T, s)
    k = seen_from(s.way) / .87
    if k > -.2:
        k = max(k, .5)
        wide = .5 + .5 * k
        c, P = np.floor(T.at(s.ring) + .5), s.ring
        T.lay(ring_cells(c[0], c[1], 5 * k, 5, BRASSY), P, slack=2)
        for x0, y0, x1, y1, metal, side, teeth, bow in FAN:
            T.lay(key_cells((c[0] + round(x0 * k), c[1] + y0), (c[0] + round(x1 * wide), c[1] + y1), metal, side, teeth, bow), P, slack=2)
    w = loop_width(s.way)
    if w:
        T.stamp(T.at(s.hook) + (0, 1), LOOP[w], HIDE, s.hook, slack=1.5)
    T.inked(2.2)


# a shackle: a bow of iron on a box lock; seen square, and nearly on edge
CUFF = {8: ('..hhhm..',
            '.hmmmmd.',
            'hmd..hmd',
            'hm....md',
            'hm....rd',
            'hmd..hrd',
            '.hhhmmd.',
            '.hmKKmd.',
            '.mrKmdd.',
            '..dddd..'),
        5: ('.hhm.',
            'hmmmd',
            'hm.md',
            'hm.md',
            'hm.md',
            'hm.rd',
            'hhmmd',
            'hmKmd',
            'mrKdd',
            '.ddd.')}
SHACKLE = dict(h=S7, m=S6, d=S4, r=look.RUST[2], K=S1)


def irons(T, s):
    """One shackle over a strap on the belt, and the other below it on two links."""
    k = seen_from(s.aft) / .87
    if k < .1:
        return
    a, P, wide = np.floor(T.at(s.peg) + .5), s.peg, k > .6
    cuff, x = CUFF[8 if wide else 5], 1.5 if wide else .5
    T.stamp(a + (-x, 7), cuff, SHACKLE, P, slack=2)
    T.stamp(a + (x + 1, 21), cuff, SHACKLE, P, slack=2)
    links(T, a + (-x + .5, 11), a + (x + .5, 17), P, P, dict(h=S7, m=S6, d=S5), slack=2)
    T.stamp(a, LOOP[loop_width(s.aft)], HIDE, P, slack=2)
