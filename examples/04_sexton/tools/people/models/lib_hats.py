"""What the caps, the pilgrim's hat and the commander's helm share: no texel of a colour stands alone, but what was set by hand."""
import exact
from hook import *


def settled(E, rounds=2):
    """A texel unlike all eight round it takes the colour beside it that is nearest to its own. Ink, what glows and what is stamped stay."""
    c, on = E.img[..., :3].astype(int), E.img[..., 3] > 0
    line = on & (c == [int(look.OUT[i:i + 2], 16) for i in (1, 3, 5)]).all(-1)
    h, w = on.shape
    for _ in range(rounds):
        for y, x in np.argwhere(on & ~line & ~E.glow & ~E.set):
            box = [(j, i) for j in range(max(y - 1, 0), min(y + 2, h)) for i in range(max(x - 1, 0), min(x + 2, w)) if (j, i) != (y, x) and on[j, i]]
            if box and not any((c[q] == c[y, x]).all() for q in box):
                own = [q for q in box if not line[q] and not E.glow[q]]                 # shut in by ink it goes under it
                c[y, x] = c[min(own or box, key=lambda q: (exact.total(abs(c[q] - c[y, x])), q))]
    E.img[..., :3] = c.astype(np.uint8)
