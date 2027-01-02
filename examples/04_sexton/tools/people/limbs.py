"""An arm is its own pictures, so that any body can stand, walk or strike with any
arms: an upper arm in its sleeve, and what is below the elbow, bare, of iron, a
hook, or a coat's long sleeve and the hand it lets out. Each is cut by a
stand-in for the body behind it.
"""
from pieces import *


def mass(self, head=True, plate=False, hem=13.6, pads=True):
    """The body an arm or a thing in the hand is in front of or behind."""
    L = 'under'
    t = .95 if plate else T1
    self.add(L, 'u trunk', 'chest', lambda p: self.trunk(p) - t, 'cloth', ((0, 0, 26.5), 10.4), free=True)
    self.add(L, 'u skirt', 'hips', lambda p: self.sheath(p, hem, 22.5 + DOWN_, lambda t: 2.75 + .75 * t, over=.6), 'cloth', ((0, 0, 17.6), 9.5), free=True)
    for s in SIDES:
        self.add(L, 'u leg', f'thigh{s}', lambda p, s=s: self.leg(s, p) - .5, 'cloth', ((2.2 * s, .2, 11.5), 12.5), free=True)
    if head:
        r = (3.1, 3.3, 3.9) if plate else (2.75, 3.05, 3.4)
        self.add(L, 'u head', 'head', E((0, .2, 38.4), r), 'cloth', ((0, .2, 38.4), max(r) + .1))
    self.add(L, 'u neck', 'chest', sdf.capsule((0, -.5, 33.0), (0, .3, 36.4), 1.5), 'cloth', ((0, 0, 34.7), 3.5))
    if plate and pads:
        for s in SIDES:
            c = (5.05, -.45, 31.35)
            S_ = [((.36, 0, .933), 2.12), ((1, 0, 0), 2.36), ((0, 1, 0), 2.5), ((0, -1, 0), 2.56), ((-1, 0, 0), 1.42), ((-.24, 0, -.97), 1.90)]
            full = blend(hull(c, S_, s), E((4.85 * s, -.45, 31.05), (3.05, 3.20, 3.45)), .52)
            top = .34 if BODY == 'giant' else 0.0                          # as thick as the pad is with its second skin: the champion's arm is stout enough to show through less
            self.add(L, 'u pauldron', 'chest', both(lambda q, full=full: full(q) - top, hull(c, [((-.24, 0, -.97), 1.90), ((-1, 0, 0), 1.6)], s)), 'cloth', ((4.95 * s, -.4, 31.4), 4.1 + top))
    return self


def limb(piece, pose, facing, cutters=True):
    """(solid, its layer, what cuts it) of one half of an arm; a Warden's is whole."""
    kind, _, rest = piece.partition('_')
    s = 1 if piece.endswith('_r') else -1
    p = Person(pose, facing)
    if kind == 'mail':
        p.arm_plate(s)
        return p, 'arm', (mass(p, plate=True) and ('under',)) if cutters else ()
    if kind == 'upr':
        p.upper_arm(rest[:-2], s)
        if cutters:
            mass(p)
    elif kind == 'cuff':
        p.long_sleeve(s)
        if cutters:
            mass(p).stand_in(s, 'upper').stand_in(s, 'hand')
    else:
        getattr(p, 'arm_' + rest[:-2])(s, kind == 'hand')
        for q in p.parts:
            q.layer = 'arm'
        if cutters:
            mass(p).stand_in(s, 'cuff' if kind == 'hand' else 'upper')
    return p, 'arm', ('under',) if cutters else ()
