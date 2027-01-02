"""The lean man's boots, which the other men wear too, as they were accepted.

In the clips of `EARLY` they are cut by plain hose, which ends level with the
top of the shin, so that in a low pose the boot's picture has the thigh above it
as well. In a fight and in any other clip they are cut by the hose they are worn
with (`trunk.py`), as the women's are and as the two grafts that are a boot in
irons, which are built on `plain_boot`."""
from hook import *

EARLY = ('idle', 'walk', 'sit', 'kneel', 'crouch', 'sneak', 'lie')
plain_boot = Person.leg_boot                                               # `folk.py`'s


def leg_boot(self, s, cuffed=False):
    if any(self.b.pose is p for c in EARLY for p in listing.CLIPS[c].poses):
        self.parts = []
        self.add('trunk', 'shirt', 'chest', self.trunk, 'linen', ((0, 0, 26.5), 9.3), free=True)
        for a in SIDES:
            self.add('trunk', 'hose', f'thigh{a}', lambda p, a=a: np.maximum(self.leg(a, p), 10.8 - self.q(f'shin{a}', p)[..., 2]), 'hose', ((2.2 * a, 0, 16), 7.6), free=True)
    return plain_boot(self, s)


if LEAN:
    Person.leg_boot = leg_boot                                             # and not by `draws`: it is the painter's own boot, traced as one
