"""A page of scripture nailed to the breast: two columns and a red initial, torn off along the foot."""
import exact
from lib_small import *

NAIL, OFF = (1.95, 3.1, 31.3), .95                                                # on their right breast, clear of what fastens the clothes
WIDE, TALL, COLS = 3.6, 5.4, 13


@draws(Person, 'page')
def page(self):
    self.add('page', 'pg_skin', 'chest', lambda p: np.maximum(self.trunk(p) - .8, 23.0 - self.q('chest', p)[..., 2]) * .9, 'dark', ((0, 0, 29.0), 8.5), free=True)
    self.nail = settle(self, where_(self, 'chest', NAIL), OFF)[0]
    self.hangs = fall(self, self.nail, TALL, OFF)
    return self


adds('chest', 'page')
# paper: l lit, p plain, q in shade, o stained; t the words; r R the initial; i j K the nail, u its rust
PAPER = dict(l='#d8ccae', p='#b9ac8d', q='#94866a', o='#6d6045', t='#4a3f2a', r='#a02a26', R='#801c1e', i=look.SOOT[7], j=look.SOOT[5], K=look.SOOT[1], u=look.RUST[2])
FRONT = ('lllllllllpppq',
         'lppppiijppppq',
         'lppppijKKpppq',
         'lrrppjKKppppq',
         'lrpRppupttttq',
         'lrpRttuppppqq',
         'lrrpppptttttq',
         'lpptttppppppq',
         'lpppppptttttq',
         'ltttttppppppq',
         'lpppppppppppq',
         'lttttppttttpq',
         'lppppppppppoq',
         'ltttttpttppoo',
         'lppppppppppoo',
         'ltttpptttpoo.',
         'lpppp.pppppo.',
         'qpp....ppq...',
         '.q......q....')
SIDE = ('..p', 'iip', 'KKp', 'lKp', 'lqp', 'ltp', 'ltp', 'lqp', 'ltp', 'ltp', 'lqp', 'ltp', 'ltp', 'lqp', 'lqo', 'loo', 'lo.', 'l..')   # from the side a sliver, its near edge hanging lower
TORN = (0, 0, 1, 2, 3, 3, 1, 0, 0, 1, 2, 3, 3)                                     # what is gone along the foot, by column


@ends('page')
def _(E):
    T, s = Lay(E), E.s
    a = T.at(s.nail)
    if E.name == 'lying':
        m = np.array(s.b.seg['chest'].m)
        U, V = -m[:, 0], -m[:, 2]
        v = np.abs(T.at(s.nail + V) - a).max()                                     # texels a unit down the page

        def paint(x, y):
            i, j = min(int(x / WIDE * COLS), COLS - 1), int(y * v)
            if y * v > TALL * v - TORN[i] * .8:
                return
            if j in (1, 2) and i in (1, 2, 3, 4):
                return PAPER['r']
            return PAPER['t' if j % 2 and i not in (0, 6, COLS - 1) and i < 11 - j % 4 else 'l' if i == 0 or j == 0 else 'q' if i == COLS - 1 else 'p']
        flat(T, s.nail - U * WIDE / 2 - V * .3, U, V, WIDE, TALL, paint, slack=2.5, heavy=True)
        T.stamp(a, ('iiK', 'iKK'), PAPER, s.nail, slack=3, heavy=True)
    elif E.seen('chest', (0, 1, 0)) > .3:
        rows = FRONT if E.facing == 's' else sheared(FRONT, 7)
        T.stamp(a + (0, (len(rows) - 1) / 2 - 1), rows, PAPER, s.nail, slack=3, heavy=True)
    elif E.facing == 'e':
        way = T.at(s.hangs)
        for j, r in enumerate(SIDE):
            x, y = exact.interp(a[1] + j, way[:, 1], way[:, 0]), a[1] + j - 1
            for i, c in enumerate(r):
                if c in PAPER:
                    T.put(x + i - .6, y, PAPER[c], s.nail, 3, None, True)
    T.inked()
