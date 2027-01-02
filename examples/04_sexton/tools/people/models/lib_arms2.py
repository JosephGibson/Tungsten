"""What the gun arm, the quick hand and the tuned claw share: a last pass over a finished picture."""
import exact
from hook import *


def tidy(E, keep=None, rounds=2):
    """A texel unlike all eight round it, that no stamp set there, is a mistake of the tracing: it takes the colour nearest its own beside it."""
    ink_ = np.array([int(look.OUT[i:i + 2], 16) for i in (1, 3, 5)])
    for _ in range(rounds):
        a = E.img[..., :3].astype(int)
        on = E.img[..., 3] > 0
        c = np.where(on, (a[..., 0] << 16) | (a[..., 1] << 8) | a[..., 2], -1)
        ink_on = on & (exact.total(np.abs(a - ink_), -1) == 0)
        q = np.pad(c, 1, constant_values=-2)
        off = [(dy, dx) for dy in (-1, 0, 1) for dx in (-1, 0, 1) if dy or dx]
        nb = np.stack([q[1 + dy:q.shape[0] - 1 + dy, 1 + dx:q.shape[1] - 1 + dx] for dy, dx in off])
        lone = on & ~ink_on & ~E.set & ~E.glow & ~(nb == c).any(0)
        if keep is not None:
            lone &= ~keep
        ys, xs = np.nonzero(lone)
        if not len(ys):
            return
        for y, x in zip(ys, xs):
            best = None
            for dy, dx in off:
                j, i = y + dy, x + dx
                if 0 <= j < a.shape[0] and 0 <= i < a.shape[1] and on[j, i] and not ink_on[j, i] and not E.glow[j, i]:
                    d = int(exact.total(np.abs(a[j, i] - a[y, x])))
                    if best is None or d < best[0]:
                        best = d, a[j, i]
            if best is not None:
                E.img[y, x, :3] = best[1]
