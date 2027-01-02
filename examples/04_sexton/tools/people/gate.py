"""What a script can prove about the people's pictures, to run after every redraw.

    python3 -B tools/people/gate.py [piece ...] [bodies=gaunt,giant]
    python3 -B tools/people/gate.py whole [bodies=...]

Of each picture kept (`store.py`):
  alpha   half-clear texels                                            must be 0
  ramp    colours that are a step of no ramp                           must be 0
  stray   specks apart from the rest of it, under 9 texels             must be 0
  lone    texels unlike all eight round them, ink and glow aside       under 3 in 1,000
  ink     how wide its outline is, on the lit side and the shadow side 1 and 2
Of each person, every garment on every body in every clip and facing:
  apart   what hangs in the air beside them, under 60 texels           must be 0
  gap     ground seen through them in a hole under 14 texels           counted, the worst named

It exits 1 where a picture has half-clear texels or a colour of no ramp. The
rest is for the eye: an accepted picture may have a loose strand of hair.
"""
import re
import sys
import time

import numpy as np

import bake
import compose
import exact
import hook
import look
import store

OURS = tuple(b for b in compose.ALL if b != 'giant')
CLOTHES = dict(smock=dict(wear=('smock',)), apron=dict(wear=('smock', 'apron')), overall=dict(wear=('overall',)), coat=dict(wear=('coat',)), plate=dict(wear=('plate',)),
               habit=dict(wear=('habit',), chest=('mantle', 'hood_down')), hooded=dict(wear=('habit',), chest=('mantle',), hat='habit_hood'))
CHAMPIONS = dict(plate=dict(wear=('plate',), hat='visor'))
MOVES = ('stand', 'walk', 'run', 'sit', 'kneel', 'lie', 'crouch', 'sneak', 'stoop', 'reach', 'throw', 'eat', 'talk', 'hurt', 'fall')
RGB = lambda a: (a[..., 0].astype(np.int32) << 16) | (a[..., 1].astype(np.int32) << 8) | a[..., 2]
INK = int(look.OUT[1:7], 16)


def known():
    """Every colour a picture may have: the ramps, and what the models stamp by name (lids, whites, irises, sockets)."""
    out = {INK} | {int(h[1:7], 16) for m in look.MATERIALS.values() for h in m.ramp}
    for v in vars(look).values():
        if isinstance(v, tuple) and v and all(isinstance(x, str) and x.startswith('#') for x in v):
            out |= {int(h[1:7], 16) for h in v}
    for p in hook.MODELS.glob('*.py'):
        out |= {int(h, 16) for h in re.findall(r"'#([0-9a-fA-F]{6})'", p.read_text(encoding='utf-8'))}
    return np.array(sorted(out))


def parts(m, corners=True):
    """Every piece of a mask that hangs together, over the corners too or by the sides alone: (labels, sizes), by runs."""
    lab, par, old, reach = np.zeros(m.shape, np.int32), [0], [], int(corners)

    def find(i):
        while par[i] != i:
            par[i] = par[par[i]]
            i = par[i]
        return i
    for y in range(m.shape[0]):
        r = np.flatnonzero(np.diff(np.concatenate(([0], m[y].astype(np.int8), [0]))))
        new = []
        for a, b in zip(r[::2], r[1::2]):
            hit = [n for c, d, n in old if c < b + reach and d > a - reach]
            if hit:
                n = find(hit[0])
                for q in hit[1:]:
                    par[find(q)] = n
            else:
                n = len(par)
                par.append(n)
            lab[y, a:b] = n
            new.append((a, b, n))
        old = new
    lab = np.array([find(i) for i in range(len(par))])[lab]
    return lab, np.bincount(lab.ravel(), minlength=len(par))


def holes(m):
    """[(texels, x, y)] of the clear places closed in on all sides."""
    lab, n = parts(~np.pad(m, 1), corners=False)
    return [(int(n[i]), *(int(v) - 1 for v in np.argwhere(lab == i)[0][::-1])) for i in np.flatnonzero(n) if i and i != lab[0, 0]]


def ink_widths(ink, on):
    """How many ink texels lie between the clear and the thing: from the left and the top, and from the right and below."""
    out = []
    for a, b in ((on, ink), (on.T, ink.T), (on[:, ::-1], ink[:, ::-1]), (on.T[:, ::-1], ink.T[:, ::-1])):
        rows = np.flatnonzero(a.any(1))
        first = a[rows].argmax(1)
        out.append([int((~b[y, f:f + 12]).argmax()) if (~b[y, f:f + 12]).any() else 12 for y, f in zip(rows, first)])
    return tuple(float(np.median(out[i] + out[i + 1])) for i in (0, 2))


def measured(d, colours):
    """One picture's numbers, or None for one with nothing on it."""
    a, glow = d['img'], d['glow']
    alpha, c = a[..., 3], RGB(a)
    on = alpha > 0
    if exact.total(on) < 2:
        return None
    n = parts(on)[1]
    q = np.pad(np.where(on, c, -1), 1, constant_values=-2)
    h, w = q.shape
    near = np.stack([q[1 + dy:h - 1 + dy, 1 + dx:w - 1 + dx] for dy in (-1, 0, 1) for dx in (-1, 0, 1) if dy or dx])
    return dict(alpha=int(exact.total(on & (alpha < 255))), ramp=int(exact.total(on & ~np.isin(c, colours))), stray=[int(n[i]) for i in np.flatnonzero((n > 0) & (n < 9)) if i],
                lone=round(1000 * float(exact.total(on & (c != INK) & ~glow & ~(near == c).any(0))) / float(exact.total(on)), 1), ink=ink_widths((c == INK) & on, on))


COLOURS = known()


def one(job):
    (piece, pose, k, facing), body = job
    return job, measured(store.picture(piece, pose, k, facing, body), COLOURS)


def person(job):
    on = compose.together(*job[:2], **job[2])[0][..., 3] > 0
    n = parts(on)[1]
    big = n[1:].argmax() + 1 if len(n) > 1 else 0
    return job, [int(n[i]) for i in np.flatnonzero((n > 0) & (n < 60)) if i and i != big], [h for h in holes(on) if h[0] < 14]


def whole(own, jobs=4):
    todo = [(dict(body=b, hair='cropped', **l), f, dict(move=m, k=k)) for b in own for l in (CHAMPIONS if b == 'giant' else CLOTHES).values() for f in bake.FACINGS for m in MOVES
            for k in range(len(bake.shows('idle' if m == 'stand' else m)))]
    with store.pool(jobs) as pool:
        got = pool.map(person, todo, chunksize=16)
    say = lambda j: f"{j[0]['body']} {'+'.join(j[0]['wear'])}{' hooded' if j[0].get('hat') == 'habit_hood' else ''} {j[2]['move']}{j[2]['k']} {j[1]}"
    loose = [(say(j), a) for j, a, _ in got if a]
    gaps = sorted(((say(j), g) for j, _, g in got if g), key=lambda q: -sum(h[0] for h in q[1]))
    print(f'{len(got)} people; {len(loose)} with something in the air; {len(gaps)} with a small gap')
    for what, rows in (('in the air', loose[:14]), ('gap', gaps[:14])):
        for name, v in rows:
            print(f'  {what}: {name}', v[:4])


def pictures(own, want, jobs=4):
    store.current(own)
    mine = [(home, piece, b) for b in own for home, piece in store.pieces_of((b,)) if not want or piece in want]
    todo = [(j, b) for home, piece, b in mine for j in store.pictures(home, piece, drawn=True)]
    lacks = sum(len(store.pictures(home, piece)) for home, piece, _ in mine) - len(todo)
    with store.pool(jobs) as pool:
        got = pool.map(one, todo, chunksize=32)
    by, fails, rows = {}, {k: 0 for k in ('alpha', 'ramp', 'stray', 'lone', 'ink')}, []
    for (job, body), r in got:
        by.setdefault(job[0], []).append((body, job, r))
    for piece, rs in sorted(by.items()):
        rs = [q for q in rs if q[2]]
        if not rs:
            continue
        f = {k: sum(bool(r[k]) for *_, r in rs) for k in ('alpha', 'ramp', 'stray')} | {'lone': sum(r['lone'] > 3 for *_, r in rs), 'ink': sum(r['ink'] != (1.0, 2.0) for *_, r in rs)}
        fails = {k: fails[k] + f[k] for k in fails}
        if f['alpha'] or f['ramp'] or f['stray'] or f['lone'] > .1 * len(rs):
            body, job, r = max(rs, key=lambda q: (q[2]['alpha'] + q[2]['ramp'], len(q[2]['stray']), q[2]['lone']))
            rows.append(f'  {piece:18s}{len(rs):5d}  ' + '  '.join(f'{k} {v:4d}' for k, v in f.items()) + f'   worst {body} {store.name_of(job)} {r}')
    print(len(got), 'pictures of', len(by), 'pieces,', lacks, 'of them not drawn yet; those that fail:', fails)
    print(*rows, sep='\n')
    return fails['alpha'] or fails['ramp']


if __name__ == '__main__':
    A = dict(a.split('=', 1) for a in sys.argv[1:] if '=' in a)
    asked, t = [a for a in sys.argv[1:] if '=' not in a], time.time()
    of = A.get('bodies', ','.join(compose.ALL)).split(',')
    bad = whole(of) if 'whole' in asked else pictures(of, asked)
    print(f'{time.time() - t:.0f} s')
    sys.exit(bool(bad))
