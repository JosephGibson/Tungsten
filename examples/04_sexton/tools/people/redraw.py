"""The painter against the pictures the owner accepted, every one of them but the
paths and the flashes (`fx_*`), which are not drawn here.

    python3 -B tools/people/redraw.py target/tungsten/mockup/people-pass/accepted [bodies=giant,gaunt] [jobs=4]

draws what the store lacks, a body at a time, and sets each picture beside the
accepted one. It passes when its outline is the same and at most 1 in 100 of its
texels differ in colour, and at most 1 in 100 in a normal by more than 4 of 255.
For one that does not, the accepted code, copied out of its folder first and
its two clashes of names mended as they are here, is asked what it draws now:
where that is this painter's picture, the accepted one was kept from before a
file it comes from last changed, and no painter gives it back. Where it is not, this painter draws it once more by numpy's own arithmetic,
which the accepted ones were drawn by: where that gives the accepted one, all
that is apart is a tie, a rope's first strand or a stitch that falls right between
two texels, and `exact.py` settles it the other way on every machine. What is
past the line is listed with its cause in `target/tungsten/people/redrawn.json`.
It exits 1 where a picture is not drawn, where more than 1 in 50 are past the
line, or where one is past it by neither cause.
"""
import json
import multiprocessing
import os
import pathlib
import shutil
import subprocess
import sys
import tempfile
import time

import numpy as np

import bake
import bodies
import exact
import hook
import store

LINE, NORMAL, MOST = .01, 4, .02
KEPT, TIE, OURS = 'kept from before its code last changed', "a tie, which numpy's own arithmetic settles the other way", 'this painter'


# a part of one model that had another's name, and was painted by it: in the habit and the packs as in the hat and the halberd. {file: (its name, its name here)}
CLASHES = {'peaked.py': ('pk_band', 'hp_band'), 'halberd.py': ('hb_skull', 'hl_skull')}


def job_of(name):
    piece, pose, k, facing = name.rsplit('_', 3)
    return piece, pose, int(k), facing


def apart(a, b):
    """(texels of the outline, the share of texels in colour, that in a normal) two pictures are apart by, and whether they are the same in all."""
    box = np.concatenate([np.minimum(a['box'], b['box'])[:2], np.maximum(a['box'], b['box'])[2:]])

    def laid(d, k, empty):
        out = np.full((box[3] - box[1], box[2] - box[0], *d[k].shape[2:]), empty, d[k].dtype)
        x, y = d['box'][:2] - box[:2]
        out[y:y + d[k].shape[0], x:x + d[k].shape[1]] = d[k]
        return out
    (i, j), (n, m), (g, h) = ((laid(a, k, e), laid(b, k, e)) for k, e in (('img', 0), ('nrm', 0), ('glow', False)))
    on, was = i[..., 3] > 0, j[..., 3] > 0
    both, all_ = on & was, max(int(np.count_nonzero(was)), 1)
    colour = ((i != j).any(-1) | (g != h)) & both
    normal = np.abs(n.astype(int) - m)[..., :3].max(-1) * both
    same = np.array_equal(i, j) and np.array_equal(n, m) and np.array_equal(g, h) and np.abs(a['at'] - b['at']).max() < 1e-6 and np.allclose(a['flags'], b['flags'], atol=1e-6)
    return int(np.count_nonzero(on != was)), np.count_nonzero(colour) / all_, np.count_nonzero(normal > NORMAL) / all_, bool(same)


def passes(r):
    return r[0] == 0 and r[1] <= LINE and r[2] <= LINE


def _loaded(path):
    with np.load(path) as d:
        return {n: d[n] for n in d.files}


def _accepted(home, job):
    return _loaded(ACCEPTED / 'pictures' / home / f'{job[0]}_{job[1]}_{job[2]}_{job[3]}.npz')


def _one(what):
    """(a picture's name, its differences) against the accepted one."""
    home, job, kept = what
    try:
        return home, job, apart(store.draw(job) if kept is None else _loaded(kept), _accepted(home, job))
    except Exception as e:                                                   # named with the rest
        return home, job, f'{type(e).__name__}: {e}'


AGAIN = '''
import json, sys
sys.path.insert(0, 'kit')
import bake
bake.CACHE = 'drawn'
for job in json.load(open(sys.argv[1])):
    try:
        bake.draw(tuple(job))
    except Exception as e:
        print(job, type(e).__name__, e, file=sys.stderr)
'''


def again(jobs, workers):
    """What the accepted code draws now: {(home, job): its picture}. It runs in a copy, since it writes beside itself and nothing may in there."""
    out = {}
    with tempfile.TemporaryDirectory(dir=store.KEPT) as at:
        at = pathlib.Path(at)
        for part in ('kit', 'redraw'):
            shutil.copytree(ACCEPTED / 'code' / part, at / part, symlinks=False)
        for name, (was, now) in CLASHES.items():
            p = at / 'redraw' / name
            p.write_text(p.read_text().replace(was, now))
        for home in {h for h, _ in jobs}:
            (at / 'drawn' / home).mkdir(parents=True)
        (at / 'again.py').write_text(AGAIN)
        runs = []
        for n in range(workers):
            (at / f'{n}.json').write_text(json.dumps([j for _, j in jobs[n::workers]]))
            runs.append(subprocess.Popen([sys.executable, '-B', '-W', 'ignore', 'again.py', f'{n}.json'], cwd=at, stdout=subprocess.DEVNULL))
        for r in runs:
            r.wait()
        for home, job in jobs:
            p = at / 'drawn' / home / f'{job[0]}_{job[1]}_{job[2]}_{job[3]}.npz'
            if p.exists():
                out[home, job] = _loaded(p)
    return out


def _by_numpy():
    """Puts numpy's own functions under the names of `exact.py`'s, in a process that draws nothing that is kept."""
    own = lambda n: getattr(np, n)
    for n, its in dict(sin='sin', cos='cos', angle='arctan2', arccos='arccos', arcsin='arcsin', exp='exp', log='log', hypot='hypot', by='matmul', interp='interp').items():
        setattr(exact, n, own(its))
    exact.total = lambda v, axis=None, keepdims=False: own('sum')(v, axis=axis, keepdims=keepdims)
    exact.middle = lambda v, axis=None: own('mean')(v, axis=axis)
    exact.running = lambda v, axis=0: own('cumsum')(v, axis)
    exact.length = lambda v, axis=None, keepdims=False: own('linalg').norm(v, axis=axis, keepdims=keepdims)
    exact.inverse = own('linalg').inv
    exact.raised = lambda x, p: np.where(np.asarray(x) > 0, own('power')(np.maximum(x, 1e-300), p), 0.0)[()]


def _tied(what):
    home, job = what
    hook.FIELD.clear()
    return passes(apart(bake.draw(job), _accepted(home, job)))                # not `store.draw`, which lets nothing run that a key does not hold


def ties(jobs, workers):
    """Those of the jobs that come out as accepted by numpy's own arithmetic."""
    with multiprocessing.get_context('fork').Pool(workers, _by_numpy) as them:
        return {what for what, so in zip(jobs, them.imap(_tied, jobs, chunksize=1)) if so}


def body_(workers):
    """This process's body: what it owns of the accepted pictures, and the lean man what all share."""
    t, own = time.time(), {j: bake.home(j[0], bake.BODY, j[1]) for j in store.own_jobs()}
    mine = [(h, job_of(p.stem)) for h in (bake.BODY,) + (('any',) if bake.BODY == 'man_lean' else ()) for p in sorted((ACCEPTED / 'pictures' / h).glob('*.npz')) if not p.stem.startswith('fx_')]
    listed = {j for _, j in mine if j in own}
    missing = [j for j in store.index({p for p, *_ in listed}) if j in listed]
    bad = store.fill(missing, workers)
    if missing:
        store.index({p for p, *_ in listed})
    kept = {j: store.path(own[j], j, store.key_of(j, bake.BODY)) for j in listed}
    with store.pool(workers) as them:
        got = list(them.imap(_one, [(h, j, kept.get(j)) for h, j in mine], chunksize=16))
    failed = [f'{j}: {r}' for _, j, r in got if isinstance(r, str)]
    past = [(h, j, r) for h, j, r in got if not isinstance(r, str) and not passes(r)]
    now = again([(h, j) for h, j, _ in past], workers) if past else {}
    so = {(h, j) for h, j, _ in past if (h, j) in now and passes(apart(_loaded(kept[j]) if j in kept else store.draw(j), now[h, j]))}
    tied = ties([(h, j) for h, j, _ in past if (h, j) not in so], workers) if len(so) < len(past) else set()
    rows = [dict(body=bake.BODY, home=h, job=j, outline=r[0], colour=round(r[1], 4), normal=round(r[2], 4), why=KEPT if (h, j) in so else TIE if (h, j) in tied else OURS) for h, j, r in past]
    same = sum(1 for *_, r in got if not isinstance(r, str) and r[3])
    return dict(body=bake.BODY, pictures=len(got), same=same, within=len(got) - same - len(past) - len(failed), past=rows, failed=bad + failed, drawn=len(missing), seconds=round(time.time() - t))


def main():
    args = dict(a.split('=', 1) for a in sys.argv[2:] if '=' in a)
    workers = int(args.get('jobs', 4))
    if 'mine' in sys.argv:
        print(json.dumps(body_(workers)))
        return
    sums = []
    for b in args['bodies'].split(',') if 'bodies' in args else bodies.BODIES:
        r = subprocess.run([sys.executable, '-B', '-W', 'ignore', __file__, sys.argv[1], 'mine', f'jobs={workers}'], env={**os.environ, 'BODY': b}, stdout=subprocess.PIPE, text=True)
        if r.returncode:
            sys.exit(f'{b}: failed, as said above')
        s = json.loads(r.stdout.splitlines()[-1])
        sums.append(s)
        print(f"{b}: {s['pictures']} pictures, {s['same']} the same, {s['within']} within the line, {len(s['past'])} past it; {s['seconds']} s", flush=True)
        for p in s['past']:
            print(f"   {' '.join(map(str, p['job']))}: outline {p['outline']}, colour {100 * p['colour']:.1f} %, normals {100 * p['normal']:.1f} %: {p['why']}")
        for e in s['failed']:
            print('   NOT DRAWN', e)
    all_, past, failed = (sum(f(s) for s in sums) for f in (lambda s: s['pictures'], lambda s: len(s['past']), lambda s: len(s['failed'])))
    whys = [p['why'] for s in sums for p in s['past']]
    (store.KEPT / 'redrawn.json').write_text(json.dumps([p for s in sums for p in s['past']], indent=1))
    print(f"all: {all_} pictures, {sum(s['same'] for s in sums)} the same, {sum(s['within'] for s in sums)} within the line, {past} past it ({100 * past / max(all_, 1):.2f} %), {failed} not drawn")
    print('past it: ' + '; '.join(f'{whys.count(w)} {w}' for w in (KEPT, TIE, OURS)))
    sys.exit(bool(failed or OURS in whys or past > MOST * all_))


if __name__ == '__main__':
    ACCEPTED = pathlib.Path(sys.argv[1]).resolve()
    main()
