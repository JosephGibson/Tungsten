"""What scars and ink share. A mark is a small picture for each way the head is turned and each side it is seen from, laid down from
the right eye's own texel so that it rides with the skull, and kept to the narrowest of the six faces so that it lies on them all."""
from hook import *
import skull as S


def mark(name, ink, pictures):
    """`pictures`, (turn, facing): (texels to the right of the right eye, texels down from it, rows), with `ink` the grey of each
    letter. A side that has none is a side the mark is out of sight from."""
    def build(self):
        self.add(name, 'mk_face', 'head', lambda q: S.skull(q, 'woman_gaunt') * .92, 'skin', ((0, .7, 38.0), 4.6))
        return self

    def lay(E):
        got = pictures.get((E.name, E.facing))
        if got:
            right, down, rows = got
            x, y = np.floor(E.texel('head', S.on(*S.EYE, 'man')))
            E.stamp((x + right, y + down), rows, ink, middle=(0, 0))
        E.only()

    adds('scar', name)
    draws(Head, name)(build)
    ends(name)(lay)
