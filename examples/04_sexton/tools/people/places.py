"""What covers what, as the engine has it: a place for every picture, and a row
where one stands elsewhere while another shows.

Of one person, `compose.order_of` says which picture lies over which. The game
asks a number of each picture and draws by that, so this finds the numbers:

1. People are rolled by the hundred thousand (`crowd.py`). Of each two pictures
   of someone's that share `SHARE` texels or more, the upper one seen on them, it
   is noted which is under. The people of `crowd.cases` weigh more than the rest.
2. Pictures that no one person shows two of, and that lie over the same things,
   share one place (`alike`): what hangs on a chest however that is bent, an arm
   in one pose whatever it is made of. Those of them that turn alike (`turn_of`),
   or one alone, may part from the rest: that costs the game no row.
3. All start on the ladder of `order_of`'s own steps (`step`). Then each in turn
   goes where the fewest people have it the wrong way about, and gets a row where
   that pays: another place while one of a few others shows, the first row that
   fits. What no longer pays is taken out again.

    python3 -B tools/people/places.py [people=200000] [jobs=8]
    python3 -B tools/people/places.py --check 50000 --seed 20270101 [jobs=8]

The first writes `places.json`, and after it the cases the game's tests read
(`cases.py`). `Places` gives a builder what it says of each picture. The second
rolls people it never saw, as many of each body, and puts each together by the
painter's order and by the places: it exits 1 where more than one in 100 of a
body have more than `WRONG` texels of plainly another colour, or more than
`MAY_MISS` of the cases a pair the wrong way about. Both ask the store what is
current first, draw nothing, and stop where a picture of any body is not drawn.
"""
import functools
import hashlib
import json
import math
import pathlib
import sys
import time

import numpy as np

import bake
import bodies
import compose
import crowd
import dress
import png
import store
from listing import BACK, BELT, CHEST, LOW_BELT, PADS, WEAR, kind_of

HERE = pathlib.Path(__file__).resolve().parent
OUT = HERE / 'places.json'
WORST = HERE.parents[1] / 'target' / 'tungsten' / 'review' / 'people' / 'places.png'
SHARE = 3                                                                   # fewer texels than that in common, and nobody sees which is over
WRONG, PLAINLY = 10, 60                                                     # texels, and how far apart a texel's three colours are in all, of 765
GROUND = (52, 54, 58)                                                       # behind the worst
LIMIT, MAY_MISS = .01, 2
GROUPS = (tuple(b for b in bodies.BODIES if b != 'giant'), ('giant',))      # those that share pictures: the champion shares none
PEOPLE, ROUNDS = 200_000, 6                                                 # of each body
# What the search weighs. A pair the wrong way about is WHOLE for each who has it, or as much as its texels where they are few, and FIRST times that for the
# cases. A name in a row costs NAME, and SPREAD more for each that the game is told for it (`Pictures.tells`); for some to part from those they stand with, PART.
WHOLE, FIRST, NAME, SPREAD, PART = 20, 50, 20, 3, 6
TRIES, GROWS, ROWS, NAMES, SAMPLE = 6, 6, 16, 60, 16_000                    # the places tried for a row, the rows a round, a class's rows, a row's names, and by how many people


# ---- pictures, and those that stand together
LYING = ('limbs', 'held', 'pads')                                           # what is before the body in one pose and behind it in another


def lies(home, job):
    """(whether a picture is before the body, whether over what is on the chest), of what may be otherwise."""
    return tuple(int(v > 0) for v in store.flags(*job, 'man_lean' if home == 'any' else home)[:2])


def alike(home, job, lies=lies):
    """(the piece or the part of an arm, its pose where that is its own, the facing, whether it is before the body, whether over what is on a chest): pictures of
    which this is the same stand in one place."""
    piece, pose, k, facing = job
    kind = kind_of(piece)
    if kind not in LYING:
        return piece, '', facing, 1, 0
    front, high = lies(home, job)
    if kind == 'pads':
        return piece, '', facing, front, 0
    if piece.startswith('upr'):
        return f'upper {piece[-1]}', '', facing, front, high
    return f'lower {piece[-1]}' if piece.startswith(('arm_', 'hand_')) else piece, pose, facing, front, high


def step(piece, pose, facing, front, high):
    """Which of `compose.order_of`'s steps mostly draws those."""
    arm = piece.startswith(('upper', 'lower', 'cuff', 'mail'))
    if not front:                                                          # behind the body
        return 4 if arm or piece in PADS else 1
    if piece.startswith('upper'):
        return 11 if high else 9.3 if piece[-1] == 'r' else 9.1               # a strap goes round someone under the right one
    if arm:
        return 15
    if kind_of(piece) == 'held':
        return 16
    if piece in BELT:
        return 6
    if piece in BACK:
        return 15.5 if compose.away(facing) else 2
    if piece in PADS:
        return 8
    if piece in compose.OVER_ARMS:
        return 12
    if piece in compose.SLEEVE_OVER:
        return 9.2 if compose.SLEEVE_OVER[piece] == 'r' else 9
    if piece in crowd.CHESTS:
        return 10 + crowd.CHESTS.index(piece) / 100
    if piece in CHEST or piece == 'cape_chain':
        return 10.2
    if piece in WEAR or piece == 'habit':
        return 5.4 if piece == 'apron' else 5.3
    return {'trunk': 5, 'neck': 5.1}.get(piece) or (5.2 if piece.startswith('leg_') else 14 if piece in compose.COVER else 13)


class Pictures:
    """All pictures of some bodies, numbered so that those that stand together follow one another: `names` [(whose, its job)], `kind` the class of each, `classes` what
    it is, and `of` {body: {job: its number}}. A row's name is a class, those of one that turn alike (`turns`), or a picture, numbered in that order: `first` and
    `last` have the stretch of pictures each name stands for. `lies`: how each lies, where that is known otherwise than from what is drawn."""
    def __init__(self, which, lies=lies):
        pieces = [hp for hp in store.pieces_of(('man_lean',)) if hp[0] == 'any' and tuple(which) != ('giant',)]      # what all share is drawn by his process, and the champion has none of it
        pieces += [hp for b in which for hp in store.pieces_of((b,)) if hp[0] == b]
        by = {}
        for home, piece in pieces:
            for job in sorted(store.pictures(home, piece)):
                by.setdefault(alike(home, job, lies), []).append((home, job))
        self.bodies, self.of = tuple(which), {b: {} for b in which}
        self.sort(by)
        for n, (home, job) in enumerate(self.names):
            for b in which if home == 'any' else (home,):
                if bake.home(job[0], b, job[1]) == home:
                    self.of[b][job] = n

    def sort(self, by):
        """Numbers them, {a class: its pictures}."""
        number, whose = at_once()[0], {'any': 0, **{b: n for n, b in enumerate(bodies.BODIES, 1)}}
        turned = {c: sorted((number[turn_of(job)], whose[home], home, job) for home, job in its) for c, its in by.items()}
        rows = [(x, *v) for x, its in enumerate(turned.values()) for v in its]
        self.classes, self.names = list(by), [v[3:] for v in rows]
        self.kind, self.turn, self.whose = (np.array([v[n] for v in rows], np.int32) for n in range(3))      # `whose`: 0 what all share
        starts = [[0, *(1 + n for n in np.nonzero(a[1:] != a[:-1])[0].tolist()), len(rows)] for a in (self.kind, self.kind * len(number) + self.turn)]
        self.fine = np.repeat(np.arange(len(starts[1]) - 1, dtype=np.int32), [b - a for a, b in zip(starts[1], starts[1][1:])])
        self.turns = [(int(self.kind[n]), self.names[n][1]) for n in starts[1][:-1]]      # of which class they are, and one of them
        self.first = np.array([n for s in (*starts, range(len(rows) + 1)) for n in list(s)[:-1]])
        self.last = np.array([n for s in (*starts, range(len(rows) + 1)) for n in list(s)[1:]])
        self.own = np.searchsorted([x for x, _ in self.turns], np.arange(len(by) + 1))      # where each class's turns start
        many = self.last - self.first
        self.apart = many < np.concatenate([many[:len(by)] + 1, many[[x for x, _ in self.turns]], many[len(by) + self.fine]])      # whether a name stands for fewer than the one over it

    def __len__(self):
        return len(self.names)

    def load(self):
        """What is drawn of each, where its corner is and where it hangs from: for those who put people together."""
        if hasattr(self, 'mask'):
            return self
        self.mask, self.box, self.hung = [None] * len(self), np.zeros((len(self), 4), np.int32), np.zeros((len(self), 2))
        for n, (home, job) in enumerate(self.names):
            body = 'man_lean' if home == 'any' else home
            with np.load(store.path(home, job, store.key_of(job, body))) as d:
                self.mask[n], self.box[n] = d['img'][..., 3] > 0, d['box']
                self.hung[n] = compose.texels(d['at'], body, hair=compose.HAIR)
        return self

    def called(self, name):
        """The pictures a name of a row stands for, as a stretch of their numbers."""
        return int(self.first[name]), int(self.last[name])

    def names_of(self, its):
        """The names some pictures have: each one's class, its turn and itself."""
        its = np.asarray(its)
        return np.concatenate([self.kind[its], self.fine[its] + len(self.classes), its + len(self.classes) + len(self.turns)])

    def part(self, x):
        """The names of a class's own turns and pictures, as two stretches: for one of them to stand elsewhere takes no row in the game, whose pictures have a place each."""
        c, f = len(self.classes), len(self.classes) + len(self.turns)
        return slice(c + int(self.own[x]), c + int(self.own[x + 1])), slice(f + int(self.first[x]), f + int(self.last[x]))

    def tells(self, x):
        """Of every name, how many the game would be told for a row of a class by it: a picture's name for each of the class it can be on one person with."""
        a, b = self.called(x)
        by = np.zeros((1 + len(bodies.BODIES), len(_meet())), np.int32)
        for w in np.unique(self.whose[a:b]).tolist():
            by[w] = np.add.reduce(_meet()[self.turn[a:b][self.whose[a:b] == w]], axis=0, dtype=np.int32)
        every = np.add.reduce(by)
        many = np.where(self.whose == 0, every[self.turn], by[0][self.turn] + by[self.whose, self.turn])
        upto = np.concatenate([[0], np.add.accumulate(many)])
        return upto[self.last] - upto[self.first]


PICS = PLACES = None                                                         # what the processes that roll people share: made before they start, where a system forks them


def ready(which):
    """Has the pictures of some bodies loaded, in a process that has not been handed them."""
    global PICS
    if PICS is None or PICS.bodies != tuple(which):
        PICS = Pictures(which).load()


# ---- people
def stand(body, look, facing, w):
    """(which pictures, back to front; where the corner of each is, texels) of someone."""
    (clip, k), all_ = compose.order_of(look, facing, **w)
    of, points = PICS.of[body], store.points(body)[f'{clip}_{k}_{facing}']
    its, xy = [of[p[:4]] for p in all_], np.zeros((len(all_), 2), np.int32)
    for n, (i, p) in enumerate(zip(its, all_)):
        if p[4] is not None:
            p = p[4]
            to = points[p] if isinstance(p, str) else (points[p[0]][0] + p[1], points[p[0]][1] + p[2])
            to, hung = compose.texels(to, body), PICS.hung[i]
            xy[n] = math.floor(to[0] - hung[0] + .5), math.floor(to[1] - hung[1] + .5)
        xy[n] += PICS.box[i, :2]
    return its, xy


def over(its, xy, by):
    """(whose texel each is, -1 nobody's, where its corner is) of pictures put down in an order."""
    lo = np.minimum.reduce(xy)
    w, h = np.maximum.reduce([p + PICS.mask[i].shape[::-1] for i, p in zip(its, xy)]) - lo
    whose = np.full((h, w), -1, np.int32)
    for n in by:
        m = PICS.mask[its[n]]
        x, y = xy[n] - lo
        whose[y:y + m.shape[0], x:x + m.shape[1]][m] = n
    return whose, lo


def seen(its, xy):
    """[(one picture's place in the list, that of the one seen over it, on how many texels)] of someone: what lies under a third is nobody's business."""
    whose, lo = over(its, xy, range(len(its)))
    out = []
    for n, i in enumerate(its):
        m = PICS.mask[i]
        x, y = xy[n] - lo
        for top, many in enumerate(np.bincount(whose[y:y + m.shape[0], x:x + m.shape[1]][m], minlength=n).tolist()):
            if many >= SHARE and top != n:
                out.append((n, top, many))
    return out


def meeting(its, xy):
    """The same of all that share as many texels, seen or not."""
    out = []
    for n, i in enumerate(its):
        for m in range(n + 1, len(its)):
            a, b, (x, y) = PICS.mask[i], PICS.mask[its[m]], xy[m] - xy[n]
            y0, y1, x0, x1 = max(y, 0), min(y + b.shape[0], a.shape[0]), max(x, 0), min(x + b.shape[1], a.shape[1])
            many = int(np.count_nonzero(a[y0:y1, x0:x1] & b[y0 - y:y1 - y, x0 - x:x1 - x])) if y1 > y0 and x1 > x0 else 0
            if many >= SHARE:
                out.append((n, m, many))
    return out


def _rolled(what):
    """Some people as arrays: (how many pictures each has, which, how many pairs, the lower of each pair, the upper, the texels)."""
    folk, pairs = what
    many, pics, pair_, low, high, much = [], [], [], [], [], []
    for body, *who in folk:
        its, xy = stand(body, *(who if len(who) > 1 else crowd.someone(body, *who)))
        ps = pairs(its, xy)
        low += [len(pics) + m for m, _, _ in ps]
        high += [len(pics) + n for _, n, _ in ps]
        much += [n for _, _, n in ps]
        many.append(len(its)), pair_.append(len(ps))
        pics += its
    return tuple(np.array(v, np.int32) for v in (many, pics, pair_, low, high, much))


def roll(folk, jobs, pairs=seen, chunk=250):
    """Many people as `People` takes them. One is (a body, a seed), or (a body, the look, the facing, what they do)."""
    with store.pool(jobs, ready, (PICS.bodies,)) as them:
        return list(them.imap(_rolled, [(folk[i:i + chunk], pairs) for i in range(0, len(folk), chunk)], chunksize=1))


class People:
    """Many people, one after another: `pics` their pictures, each one's from `first[n]`, and `who` whose each is; `low` and `high` where in it the two of each pair
    are, `whose` whose pair it is and `weight` what it weighs the wrong way about; `by` and `start` where in `pics` each picture is, by its number."""
    def __init__(self, parts, heavy=0):
        join = lambda k, more=None: np.concatenate([p[k] if more is None else p[k] + more[n] for n, p in enumerate(parts)])
        starts = np.concatenate([[0], np.add.accumulate([len(p[1]) for p in parts])])
        many, pair_, much = join(0), join(2), join(5)
        self.pics, self.low, self.high = join(1), join(3, starts).astype(np.int32), join(4, starts).astype(np.int32)
        self.first = np.concatenate([[0], np.add.accumulate(many.astype(np.int64))])
        self.who, self.whose = np.repeat(np.arange(len(many), dtype=np.int32), many), np.repeat(np.arange(len(many), dtype=np.int32), pair_)
        self.weight = np.where(much > WRONG, WHOLE, much).astype(np.int32)
        self.weight[self.whose < heavy] *= FIRST
        self.by = np.argsort(self.pics, kind='stable').astype(np.int32)
        self.start = np.concatenate([[0], np.add.accumulate(np.bincount(self.pics, minlength=len(PICS)))])      # and past the last, their end

    def __len__(self):
        return len(self.first) - 1

    def where(self, name):
        """Where in `pics` a name of a row is shown."""
        a, b = PICS.called(name)
        return self.by[self.start[a]:self.start[b]]

    def names_on(self, some):
        """(the names of all that some people show, none that says what a wider one does; whose each is, as a place in `some`)."""
        many = self.first[some + 1] - self.first[some]
        ends = np.add.accumulate(many)
        names = PICS.names_of(self.pics[np.repeat(self.first[some] - ends + many, many) + np.arange(ends[-1])])
        on = PICS.apart[names]
        return names[on], np.tile(np.repeat(np.arange(len(some)), many), 3)[on]


# ---- the search
def gaps(at, above, w):
    """(the places of some others, in order; what it costs to stand before the first of them, between each two and after the last) for what should be above some of
    them and under the rest."""
    u, inv = np.unique(at, return_inverse=True)
    low, high = (np.bincount(inv, weights=w * on, minlength=len(u)) for on in (above, ~above))
    return u, np.concatenate([[0], np.add.accumulate(high)]) + np.add.reduce(low) - np.concatenate([[0], np.add.accumulate(low)])


def within(u, n, near):
    """A place in the nth gap, as near to another as it can be."""
    lo, hi = u[n - 1] if n > 0 else -math.inf, u[n] if n < len(u) else math.inf
    edge = min(.5, (hi - lo) / 3)
    return float(min(max(near, lo + edge), hi - edge))


class Search:
    """Where each class stands, for many people. `rows` {a class: [(another number, the names it has that by)]}, the first that fits; `place` of each number, the
    classes' own first; `node` which number each picture of everybody has now."""
    def __init__(self, them):
        n = len(PICS.classes)
        self.them, self.rows, self.base, self.node = them, {}, list(range(n)), PICS.kind[them.pics]
        self.stretch = them.start[np.append(PICS.first[:n], len(PICS))]      # each class's part of `them.by`
        self.slot = np.empty(len(them.pics), np.int32)                       # which of its class each picture of everybody is
        self.slot[them.by] = np.arange(len(them.by)) - np.repeat(self.stretch[:-1], self.stretch[1:] - self.stretch[:-1])
        self.ends = []                                                       # the pairs a class is the lower of, and the upper
        for k in (self.node[them.low], self.node[them.high]):
            self.ends.append((np.argsort(k, kind='stable').astype(np.int32), np.concatenate([[0], np.add.accumulate(np.bincount(k, minlength=n))])))
        size = them.first[1:] - them.first[:-1]
        slot = np.bincount(self.node, weights=(np.arange(len(them.pics)) - them.first[them.who]) * 1000 // size[them.who], minlength=n) / np.maximum(np.bincount(self.node, minlength=n), 1)
        self.place = np.argsort(np.lexsort((slot, [step(*c) for c in PICS.classes])), kind='stable').astype(np.float64)

    def wrong(self):
        """Which pairs are the wrong way about."""
        return self.place[self.node[self.them.low]] >= self.place[self.node[self.them.high]]

    def rank(self):
        """Whole numbers for the places that are still asked for, in the same order."""
        used = np.array([*range(len(PICS.classes)), *(n for rows in self.rows.values() for n, _ in rows)])
        self.place[used] = np.argsort(np.argsort(self.place[used], kind='stable'), kind='stable')

    def give(self, x):
        """Everybody's picture of a class the number of the first row that fits."""
        t = self.them
        at = t.by[self.stretch[x]:self.stretch[x + 1]]
        who, node = t.who[at], np.full(len(at), x, np.int32)
        for n, names in reversed(self.rows.get(x, ())):
            node[self.showing(names)[who]] = n
        self.node[at] = node

    def showing(self, names):
        """Who shows one of these."""
        on = np.zeros(len(self.them), bool)
        for name in names:
            on[self.them.who[self.them.where(name)]] = True
        return on

    def costs(self, x):
        """What each name costs a row of a class: what the game is told for it, and less where it is the class's own."""
        out = NAME + SPREAD * PICS.tells(x).astype(np.float64)
        for own in PICS.part(x):
            out[own] = PART
        out[x] = math.inf
        return out

    def pairs(self, x):
        """(where in `pics` a class is; for each pair it is in, which of those, the other's place, whether it should be above it, and the weight)."""
        t, (low, a), (high, b) = self.them, *self.ends
        low, high = low[a[x]:a[x + 1]], high[b[x]:b[x + 1]]
        above = np.zeros(len(low) + len(high), bool)
        above[len(low):] = True
        mine, other = np.concatenate([t.low[low], t.high[high]]), np.concatenate([t.high[low], t.low[high]])
        return t.by[self.stretch[x]:self.stretch[x + 1]], self.slot[mine], self.place[self.node[other]], above, np.concatenate([t.weight[low], t.weight[high]]).astype(np.float64)

    def visit(self, x):
        """A class, and what it has rows for, each where it is best; and then the rows that pay."""
        at, slot, other, above, w = self.pairs(x)
        off = lambda p, on: np.where(above[on], p <= other[on], p >= other[on]) * w[on]
        costs = lambda p: np.bincount(slot, weights=off(p[slot] if isinstance(p, np.ndarray) else p, slice(None)), minlength=len(at))
        bad = costs(self.place[self.node[at]])
        if len(at) > SAMPLE:                                                 # so many of those who have it wrong, and of the others, and each for as many as it stands for
            many = np.zeros(len(at))
            for its in (np.nonzero(bad)[0], np.nonzero(bad == 0)[0]):
                some = its[::len(its) // SAMPLE + 1]
                many[some] = len(its) / max(len(some), 1)
            now = np.add.accumulate(many > 0) - 1
            keep = many[slot] > 0
            at, slot, other, above, w = at[many > 0], now[slot[keep]], other[keep], above[keep], w[keep] * many[slot[keep]]
            bad = costs(self.place[self.node[at]])
        who = self.them.who[at]
        name, whose = self.them.names_on(who)
        cost = self.costs(x)
        cost[np.bincount(name, minlength=len(cost)) >= .98 * len(at)] = math.inf      # what everybody shows tells nobody apart

        def settle():
            """Each of its numbers where the fewest are wrong, or as near to where it is as that goes."""
            node = self.node[at][slot]
            for n in [x] + [n for n, _ in self.rows.get(x, ())]:
                on = node == n
                if on.any():
                    u, c = gaps(other[on], above[on], w[on])
                    best, here = np.minimum.reduce(c), self.place[n]
                    if best < np.add.reduce(off(here, on)) - 1e-6:
                        self.place[n] = min((within(u, int(g), here) for g in np.nonzero(c <= best + 1e-6)[0]), key=lambda p: abs(p - here))
            return costs(self.place[self.node[at]])

        def row(gain, got=0.0):
            """(what it gains, the names) of a row for those who `gain`, past those who lose by it."""
            on = gain[whose] != 0
            f, of = name[on], whose[on]
            left, names = gain.copy(), []
            while len(names) < NAMES:
                net = np.bincount(f, weights=left[of], minlength=len(cost)) - cost
                best = int(net.argmax())
                if net[best] <= 0:
                    break
                names.append(best)
                got += float(net[best])
                left[of[f == best]] = 0
            return got, names
        bad = settle()
        for _ in range(GROWS):
            if np.add.reduce(bad) <= PART or len(self.rows.get(x, ())) >= ROWS:
                break
            on = bad[slot] > 0
            u, c = gaps(other[on], above[on], w[on])
            tried, best = [], (1e-6, None, None, None)
            for g in np.argsort(c, kind='stable').tolist():
                if len(tried) == TRIES:
                    break
                if any(abs(g - t) < 2 for t in tried):
                    continue
                tried.append(g)
                p = within(u, g, self.place[x])
                gain = bad - costs(p)
                got, names = row(gain)                                       # those who gain by standing there have a row for it
                if got > best[0]:
                    best = got, 0, p, names
                here = np.where(self.node[at] == x, gain, 0.0)               # or all without a row stand there, and those who lose by that have one for where they were
                got, names = row(-here, float(np.add.reduce(here)))
                if got > best[0]:
                    best = got, None, p, names
            _, first, p, names = best
            if names is None:
                break
            if first is None:
                p, self.place[x] = self.place[x], p
            if names:
                rows = self.rows.setdefault(x, [])
                rows.insert(len(rows) if first is None else 0, (len(self.base), names))
                self.place = np.append(self.place, p)
                self.base.append(x)
                self.give(x)
            bad = settle()

    def prune(self):
        """Takes out the rows, and the names in them, that no longer pay."""
        for x, rows in list(self.rows.items()):
            at, slot, other, above, w = self.pairs(x)
            who = self.them.who[at]
            fits = [np.array([self.showing([name])[who] for name in names]) for _, names in rows]

            def cost(use):
                node = np.full(len(at), x)
                for (n, _), fit, u in reversed(list(zip(rows, fits, use))):
                    if u:
                        node[np.logical_or.reduce(fit[u])] = n
                p = self.place[node][slot]
                return np.add.reduce(np.where(above, p <= other, p >= other) * w)
            dear = self.costs(x)
            use = [list(range(len(names))) for _, names in rows]
            now = cost(use)
            for r, (_, names) in enumerate(rows):
                for gone in [use[r]] + [[n] for n in sorted(use[r], key=lambda n: np.count_nonzero(fits[r][n]))]:      # the whole row, and then a name at a time
                    if use[r] and set(gone) <= set(use[r]):
                        less = [u if n != r else [v for v in u if v not in gone] for n, u in enumerate(use)]
                        then = cost(less)
                        if then <= now + .9 * math.fsum(dear[names[n]] for n in gone):
                            use, now = less, then
            self.rows[x] = [(n, [names[v] for v in u]) for (n, names), u in zip(rows, use) if u]
            self.give(x)
            if not self.rows[x]:
                del self.rows[x]


def learn(them, say=print):
    """A search that has found its places."""
    s, t = Search(them), time.time()
    for n in range(ROUNDS + 1):
        off = s.wrong()
        who = np.zeros(len(them), bool)
        who[them.whose[off & (them.weight >= WHOLE)]] = True
        say(f'  round {n}: {np.count_nonzero(who) / len(them):.2%} of {len(them)} people have a pair of more than {WRONG} texels the wrong way about; '
            f'{sum(map(len, s.rows.values()))} rows for {len(s.rows)} of {len(PICS.classes)} classes, {sum(len(names) for r in s.rows.values() for _, names in r)} names; {time.time() - t:.0f} s', flush=True)
        if n == ROUNDS:
            return s
        each = np.zeros(len(PICS.classes))
        for end in (them.low, them.high):
            each += np.bincount(PICS.kind[them.pics[end[off]]], weights=them.weight[off], minlength=len(each))
        for x in np.argsort(-each, kind='stable')[:np.count_nonzero(each > PART)].tolist():
            s.visit(x)
        if n % 2 or n == ROUNDS - 1:
            s.prune()
        s.rank()


# ---- what is written
def word(kind):
    """What `places.json` calls pictures that stand together: `rig s`, `lower r S.guard se behind`."""
    piece, pose, facing, front, high = kind
    return ' '.join(v for v in (piece, pose, facing, '' if front else 'behind', 'high' if high else '') if v)


def calls(home, job, kind):
    """The three names a picture has there: what it stands with, those of them that turn as it does, and itself: `rig s`, `rig s: bent`, `man_lean/rig bent 0 s`."""
    return word(kind), f'{word(kind)}: {turn_of(job)[1]}', f'{home}/{job[0]} {store.name_of(job)}'


def words(pics):
    """What it calls every name a row may have."""
    return [word(c) for c in pics.classes] + [calls('', job, pics.classes[x])[1] for x, job in pics.turns] + [calls(home, job, pics.classes[x])[2] for (home, job), x in zip(pics.names, pics.kind.tolist())]


def key():
    """What `places.json` is made from, in twelve digits: every picture by its key, what puts them together, the crowd, what can be on one person, and this file."""
    h = hashlib.sha256()
    for f in ('compose.py', 'sheets.py', 'listing.py', 'clips.py', 'fight.py', 'bodies.py', 'crowd.py', 'places.py'):
        h.update(store.bare(HERE / f).encode())
    for f in ('order.json', 'over.json', 'kinds.json', 'sixteen.json'):
        h.update((HERE / f).read_bytes())
    turns, pairs = at_once()
    h.update(json.dumps([list(turns), pairs.tolist()]).encode())
    for home, piece in sorted(set(store.pieces_of())):
        h.update(json.dumps([home, piece, sorted((store.name_of(j), k) for j, k in store.pictures(home, piece).items())]).encode())
    return h.hexdigest()[:12]


def write(found):
    """`places.json`. Of each group of bodies `found` has the pictures, the place of each class and the rows; a line for each class says its place, and where it has
    rows `[its place, [another, those while one of which shows it has that], ...]`. `lies` has a digit for each picture of a piece that may be behind the body,
    in the order of their names: 1 before it, and 2 more over what is on the chest; so nothing need be drawn to know where it stands."""
    line, groups, digits = functools.partial(json.dumps, separators=(', ', ': ')), [], {}
    block = lambda its: '{\n' + ',\n'.join(f'{line(k)}: {line(v)}' for k, v in its) + '\n}'
    for pics, place, rows in found:
        said = words(pics)
        its = sorted((said[x], [p, *([q, *(said[n] for n in names)] for q, names in rows[x])] if x in rows else p) for x, p in enumerate(place))
        groups.append(f'{{"bodies": {line(pics.bodies)}, "places": {block(its)}}}')
        for home, job in sorted(pics.names):
            if kind_of(job[0]) in LYING:
                front, high = lies(home, job)
                digits[f'{home}/{job[0]}'] = digits.get(f'{home}/{job[0]}', '') + str(front + 2 * high)
    OUT.write_text(f'{{\n"key": {line(key())},\n"lies": {block(sorted(digits.items()))},\n"groups": [\n' + ',\n'.join(groups) + '\n]\n}\n')


class Places:
    """What `places.json` says, for the builders and the check, whatever is drawn."""
    def __init__(self):
        d = json.loads(OUT.read_text())
        self.key, self._lies, self._groups = d['key'], d['lies'], d['groups']

    @functools.cache
    def _digits(self, home, piece):
        return dict(zip(sorted(store.pictures(home, piece)), self._lies[f'{home}/{piece}'], strict=True))

    def lies(self, home, job):
        n = int(self._digits(home, job[0])[job])
        return n & 1, n >> 1

    def place(self, home, job):
        """Where a picture stands while none of its rows fits."""
        kind, *me = calls(home, job, alike(home, job, self.lies))
        its = next(g for g in self._groups if (home == 'giant') == (g['bodies'] == ['giant']))['places'][kind]
        return next((q for q, *names in its[1:] if not {*me}.isdisjoint(names)), its[0]) if isinstance(its, list) else its      # one that is a name of its own row stands there always

    @functools.cached_property
    def groups(self):
        """[(the pictures of some bodies, the place of each class of them, {a class: [(another place, the names it has that by)]})], all by number."""
        out = []
        for g in self._groups:
            pics = Pictures(g['bodies'], self.lies)
            number = {w: n for n, w in enumerate(words(pics))}
            its = [g['places'][word(c)] for c in pics.classes]
            rows = {x: [(q, tuple(number[n] for n in names)) for q, *names in v[1:]] for x, v in enumerate(its) if isinstance(v, list)}
            out.append((pics, [v[0] if isinstance(v, list) else v for v in its], rows))
        return out

    def rows(self):
        """{(whose, a picture's job): [(another place, [(whose, the job) of those while one of which shows it stands there])]}, the first that fits."""
        return {pics.names[n]: [(q, [pics.names[m] for m in names]) for q, names in its] for pics, _, rows in self.groups for n, its in told(pics, rows).items()}


# ---- what can be on one person
def turn_of(job):
    """(what of someone a picture turns with, how that is turned or held, the facing): two pictures can be on one person where two of these can."""
    piece, pose, k, facing = job
    kind = kind_of(piece)
    if kind == 'limbs':
        return f'arm {piece[-1]}', pose, facing
    if kind == 'body':
        return kind, f'{pose} {k}', facing
    if kind in ('held', 'pads'):
        return kind, pose, facing
    return 'chest' if piece in CHEST else 'back' if piece in BACK else 'belt' if piece in BELT else 'head', pose, facing


@functools.cache
def at_once():
    """({what `turn_of` gives: its number}, every two of them that are ever seen at once, as the first's number times how many there are and the second's), by all
    that anybody does (`dress.asked`)."""
    number, all_, stances = {}, [], set()
    for (_, _, clip, _), frames in dress.asked().items():
        for at, limbs in zip(dress.clips()[clip][0], frames):
            if limbs is not None:
                arms = [next(p for l, p in limbs.items() if l.startswith(side) and 'thing' not in l) for side in ('right', 'left')]
                stances.add((*at, *arms, *sorted(p for l, p in limbs.items() if 'thing' in l)))
    for clip, k, right, left, *held in sorted(stances):
        nod, bend, hips = compose.turned(clip, k)
        belts = {hips, *(compose.belt_turn(p, clip, k) for p in (LOW_BELT[0], 'st_')), *(['down'] if compose.lamp_down(clip, k) else [])}
        for f in bake.FACINGS:
            turns = [('body', f'{clip} {k}', f), ('head', nod, f), ('head', bend, f), *((b, bend, compose.chest_facing(clip, k, f)) for b in ('chest', 'back')), *(('belt', b, f) for b in sorted(belts)),
                     ('pads', bake.FIGHT[k] if clip == 'fight' else bend, f), ('arm r', right, f), ('arm l', left, f), *(('held', h, f) for h in held)]
            all_.append([number.setdefault(v, len(number)) for v in turns])
    wide = np.full((len(all_), max(map(len, all_))), -1, np.int64)
    for row, its in zip(wide, all_):
        row[:len(its)] = its
    pairs = []
    for a in wide.T:
        for b in wide.T:
            pairs.append(np.unique((a * len(number) + b)[(a >= 0) & (b >= 0)]))
    return number, np.unique(np.concatenate(pairs))


@functools.cache
def _meet():
    """Of each two turns, whether they are ever seen at once."""
    number, pairs = at_once()
    out = np.zeros(len(number) * len(number), bool)
    out[pairs] = True
    return out.reshape(len(number), len(number))


def told(pics, rows):
    """{a picture's number: [(another place, the pictures while one of which shows it stands there)]}, the first that fits, of the rows of its class: every two
    that can be on one person are told, whoever was rolled."""
    out = {}
    stretch = lambda names: np.unique(np.concatenate([np.arange(*pics.called(n)) for n in names] or [np.zeros(0, int)]))
    for x, its in rows.items():
        mine, parted, part = np.arange(*pics.called(x)), set(), pics.part(x)
        for q, names in its:
            own = [n for n in names if any(s.start <= n < s.stop for s in part)]
            parted |= set(stretch(own).tolist())
            others = stretch([n for n in names if n not in own])
            a, b = pics.whose[mine][:, None], pics.whose[others]
            for n, on in zip(mine.tolist(), _meet()[pics.turn[mine]][:, pics.turn[others]] & ((a == b) | (a == 0) | (b == 0))):
                if n not in parted and on.any():
                    out.setdefault(n, []).append((q, others[on].tolist()))
    return out


# ---- the check
def in_places(its):
    """A person's pictures in the order the places give, as places in their list."""
    place, rows = PLACES
    on = set(PICS.names_of(its).tolist())
    z = [next((q for q, names in rows.get(x, ()) if not names.isdisjoint(on)), place[x]) for x in PICS.kind[its].tolist()]
    return sorted(range(len(its)), key=z.__getitem__)


def coloured(body, look, i):
    """A picture in someone's dye, 0 to 255."""
    job = PICS.names[i][1]
    d = store.picture(*job, body)
    return np.rint(compose.dyed(d['img'], d['glow'], compose.dye_for(job[0], {**compose.LOOK, **look}))[..., :3] * 255).astype(np.int32)


def texels(body, look, its, xy, whose, lo, y, x):
    """The colours of some texels of someone, by whose each is."""
    out, whose = np.zeros((len(y), 3), np.int32), whose[y, x]
    for n in np.unique(whose).tolist():
        on = whose == n
        out[on] = coloured(body, look, its[n])[y[on] - xy[n, 1] + lo[1], x[on] - xy[n, 0] + lo[0]]
    return out


def apart(body, look, its, xy, by):
    """(where someone put together in another order is plainly another colour, whose each texel is by the one order and by the other, where the corner is)."""
    (a, lo), (b, _) = over(its, xy, range(len(its))), over(its, xy, by)
    off = a != b
    if np.count_nonzero(off) > WRONG:
        y, x = np.nonzero(off)
        off[y, x] = np.add.reduce(np.abs(texels(body, look, its, xy, a, lo, y, x) - texels(body, look, its, xy, b, lo, y, x)), -1) >= PLAINLY
    return off, a, b, lo


def _judged(what):
    """Of some people by their seeds: how many texels of each are plainly another colour, or where there are so few that it does not matter, are another picture's."""
    body, seeds = what
    see_of(body)
    out = []
    for seed in seeds:
        look, facing, w = crowd.someone(body, seed)
        its, xy = stand(body, look, facing, w)
        by = in_places(its)
        out.append(0 if by == sorted(by) else int(np.count_nonzero(apart(body, look, its, xy, by)[0])))
    return out


def sheet(worst):
    """The worst, each by the painter, by the places, and where they differ: four to a row."""
    tiles = []
    for _, body, seed in worst:
        look, facing, w = crowd.someone(body, seed)
        see_of(body)
        its, xy = stand(body, look, facing, w)
        off, a, b, lo = apart(body, look, its, xy, in_places(its))
        both = []
        for whose in (a, b):
            y, x = np.nonzero(whose >= 0)
            img = np.full((*whose.shape, 3), GROUND, np.int32)
            img[y, x] = texels(body, look, its, xy, whose, lo, y, x)
            both.append(img)
        both.append(np.where(off[..., None], [255, 40, 40], np.where(a[..., None] >= 0, [96, 96, 96], GROUND)))
        tiles.append(np.concatenate([np.pad(t - GROUND, ((8, 8), (8, 8), (0, 0))) + GROUND for t in both], 1))
    h, w = (max(t.shape[n] for t in tiles) for n in (0, 1))
    out = np.full((h * -(-len(tiles) // 4), w * 4, 3), GROUND, np.int32)
    for n, t in enumerate(tiles):
        y, x = n // 4 * h, n % 4 * w
        out[y:y + t.shape[0], x:x + t.shape[1]] = t
    WORST.parent.mkdir(parents=True, exist_ok=True)
    WORST.write_bytes(png.write(out.astype(np.uint8)))


@functools.cache
def written():
    """`places.json` as it is now."""
    return Places()


def see_of(body):
    """Has the pictures of a body's group and their places ready, for this process and for those that come after."""
    global PICS, PLACES
    pics, place, rows = next(g for g in written().groups if body in g[0].bodies)
    if PICS is not pics:
        PICS, PLACES = pics.load(), (place, {x: [(q, frozenset(names)) for q, names in r] for x, r in rows.items()})


def missed():
    """[(which of the cases, a picture's place in their list, that of one the painter has over it and the places under it)], seen or not."""
    out = []
    for body in bodies.BODIES:
        see_of(body)
        for n, (whose, look, facing, w) in enumerate(crowd.cases()):
            if whose == body:
                pics, xy = stand(body, look, facing, w)
                at = {m: z for z, m in enumerate(in_places(pics))}
                out += [(n, a, b, PICS.names[pics[a]], PICS.names[pics[b]]) for a, b, _ in meeting(pics, xy) if at[a] > at[b]]
    return out


def check(many, seed, jobs, say=print):
    """Whether the places hold, over people of a seed they were not made from, so many of each body."""
    places, good, worst, first = written(), True, [], seed * 1_000_000
    for body in bodies.BODIES:
        see_of(body)
        with store.pool(jobs) as them:
            got = [v for part in them.imap(_judged, [(body, range(n, min(n + 250, first + many))) for n in range(first, first + many, 250)], chunksize=1) for v in part]
        bad, kind = ([v > WRONG for v in its] for its in (got, got[::2]))
        good &= sum(bad) <= LIMIT * many
        worst += [(v, body, first + n) for n, v in enumerate(got) if v > WRONG]
        say(f'{body}: {sum(bad)} of {many} people ({sum(bad) / many:.2%}) have more than {WRONG} texels of plainly another colour; of those of a kind {sum(kind)} of {len(kind)} ({sum(kind) / len(kind):.2%})', flush=True)
    rows = [r for _, _, of in places.groups for r in of.values()]
    each = places.rows()
    say(f'{sum(map(len, rows))} rows for {len(rows)} of {sum(len(p.classes) for p, *_ in places.groups)} classes, told as {sum(map(len, each.values()))} for {len(each)} pictures with {sum(len(names) for r in each.values() for _, names in r)} names')
    off = missed()
    people = sorted({n for n, *_ in off})
    say(f'{len(people)} of the {len(crowd.cases())} cases have a pair the wrong way about' + ''.join(f'\n  {n}: {a[0]}/{a[1][0]} {store.name_of(a[1])} under {b[0]}/{b[1][0]} {store.name_of(b[1])}' for n, _, _, a, b in off))
    worst = sorted(worst, key=lambda v: (-v[0], v))[:12]
    if worst:
        sheet(worst)
        say(f'the worst, {", ".join(f"{v} texels of {body} {seed}" for v, body, seed in worst)}: {WORST}')
    return good and len(people) <= MAY_MISS


def main():
    args = dict(a.split('=', 1) for a in sys.argv[1:] if '=' in a)
    jobs, flag = int(args.get('jobs', 8)), lambda name: int(sys.argv[sys.argv.index(name) + 1])
    said = store.current()
    if left := [b for b in bodies.BODIES if said[b].split()[1] != '0']:
        sys.exit(f'not every picture of {", ".join(left)} is drawn: run tools/people/store.py for each first')
    if '--check' in sys.argv:
        if written().key != key():
            sys.exit('places.json is not what its sources make: run tools/people/places.py')
        return int(not check(flag('--check'), flag('--seed'), jobs))
    found = []
    for group in GROUPS:
        ready(group)
        cases_ = [c for c in crowd.cases() if c[0] in group]
        print(f'{", ".join(group)}: {len(PICS)} pictures in {len(PICS.classes)} classes', flush=True)
        s = learn(People(roll(cases_, jobs, meeting) + roll([(b, n) for b in group for n in range(int(args.get('people', PEOPLE)))], jobs), len(cases_)))
        found.append((PICS, s.place[:len(PICS.classes)].astype(int).tolist(), {x: [(int(s.place[n]), names) for n, names in rows] for x, rows in s.rows.items()}))
        del s
    write(found)
    written.cache_clear()
    import cases
    cases.write()
    return 0


if __name__ == '__main__':
    import places                                                           # this file once more, and the one `cases.py` knows
    sys.exit(places.main())
