"""A Warden's shoulders, each a piece of its own, so that a weapon can pass before or behind one: the plate is drawn without them, and they hang from the
wearer's own shoulders in a picture for each turn of the chest and each stance. All but the giant share them. The shapes are the plate's own
(`warden.py`), unchanged. Take the file away and the plate has them back."""
import warden
from hook import *

PART_OF = ('pauldron', 'shoulder_', 'rim_')
WHOLE = warden.plate                                                       # the plate with its shoulders on


def parted(self, layers=('pad_r', 'pad_l')):
    """The plate, its shoulders in layers of their own. They are built one after the other, each from its pauldron on."""
    WHOLE(self)
    sides, d = iter(SIDES), None
    for p in self.parts:
        n = p.name.split('#')[0]
        if p.layer != 'plate':
            continue
        if n == 'pauldron':
            d = layers[0 if next(sides) == 1 else 1]
        if n == 'haute':                                                   # the cheek of plate stands on the left one
            p.layer = layers[1]
        elif n in PART_OF or n == 'k_eagle' and d:
            p.layer = d
    return self


@draws(Person, 'plate')
def plate(self):
    return parted(self)


Person.shoulders_only = lambda self, layer='under': [p for p in parted(self, (layer + '_', layer + '_')).parts if p.layer == layer + '_']
adds('pad', 'pad_r', 'pad_l')
