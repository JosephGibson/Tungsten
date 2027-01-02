"""The pictures that are drawn already, kept under `target/tungsten/people/`, and
the drawing of those that are not.

Each is kept by a key of all it is drawn from: the files its piece runs, without
comments, and by their values the body's row, the pose, the hold, what the lists
say of the piece and the colours those files name. So a change draws again what
it changes and nothing else, whatever sheet a picture lies on.
`index.json` beside a piece's pictures names those that are current, with what
`compose.py` asks of each without opening it.

    BODY=woman_lean python3 -B tools/people/store.py [jobs=4] [pieces=smock,coat]

draws what is missing of a body, a process a body (`rigging.py`); the lean man's
draws what all share too. `count` only says how much that is, and `family=` is
all pieces of one (`library.py`). Another script asks `current` first, then
`flags`, `picture` and `points`, of any body.
"""
import ast
import functools
import hashlib
import io
import json
import os
import pathlib
import re
import subprocess
import sys
import time
import tokenize
from multiprocessing import get_all_start_methods, get_context

for _n in ('OMP_NUM_THREADS', 'OPENBLAS_NUM_THREADS'):                      # before numpy: each worker draws by itself
    os.environ.setdefault(_n, '1')

import numpy as np

import bake
import bodies
import hook
import look

HERE = pathlib.Path(__file__).resolve().parent
KEPT = pathlib.Path(os.environ.get('PEOPLE_KEPT') or HERE.parents[1] / 'target' / 'tungsten' / 'people')      # another folder for a draw that is to take nothing from here
TOOLKIT = HERE.parent / 'toolkit'
FACES_ = bake.FACINGS

# ---- what a picture is drawn by
BY_VALUE = ('bodies', 'clips', 'fight', 'house', 'listing', 'look')        # a key has what these say of its picture, and not their text
PAINTER = ('exact', 'fast', 'marks', 'hook', 'pieces', 'cloth')             # what any picture may run, beside `bake.py` itself: a body's stand-in hangs its skirt by `cloth.py`
ALSO = {'visor': ('commander',)}      # a model whose marks fall on this piece too, by the names of its parts
IN_PLATE = ('plate', 'pads', 'face')                                        # a Warden's shell, its shoulders and the neck in its collar


def _builders(piece):
    """The functions it is built by, whoever wrote them."""
    if piece in bake.HELD or piece.startswith('st_'):
        thing = piece.removeprefix('st_').removeprefix(bake.XL).removesuffix('_l')
        return [bake.THINGS.get(thing) or getattr(bake.Held, thing)]
    name = 'arm_plate' if piece.startswith('mail_') else piece[:-2] if piece.startswith(('leg_', 'arm_')) else piece
    return [getattr(c, name) for c in (bake.Person, bake.Head) if hasattr(c, name)]


def files_by_name(piece):
    """Every file a piece's pictures come from beside what all run: its own model, what builds it, and those of what it is cut by."""
    kind = bake.kind_of(piece)
    own = hook.SOURCE.get(piece, ()) + ALSO.get(piece, ()) + tuple(f.__module__ for f in _builders(piece))
    if piece in bake.FOLLOW and piece not in ('trunk', 'plate'):
        own += ('trunk',)
    if kind in ('limbs', 'held'):
        own += ('limbs',)
    if kind == 'held' or piece.startswith('st_'):
        own += ('arms',)
    if piece.startswith(('arm_', 'hand_', 'cuff_')):
        own += ('bare_arm',)
    if piece == 'plate' or piece in bake.PADS or bake.BODY == 'giant' and piece in bake.HELD:
        own += IN_PLATE
    return tuple(dict.fromkeys(own))


def _file(name):
    return next((p for p in (HERE / f'{name}.py', hook.MODELS / f'{name}.py', HERE.parent / f'{name}.py') if p.exists()), None)


@functools.cache
def bare(path):
    """A module's text without its comments, its docstrings and its blank lines: nothing it draws hangs on them."""
    text = pathlib.Path(path).read_text(encoding='utf-8')
    lines = text.splitlines()
    for t in tokenize.generate_tokens(io.StringIO(text).readline):
        if t.type == tokenize.COMMENT:
            lines[t.start[0] - 1] = lines[t.start[0] - 1][:t.start[1]]
    for n in ast.walk(ast.parse(text)):
        if isinstance(n, (ast.Module, ast.ClassDef, ast.FunctionDef)) and ast.get_docstring(n, clean=False) is not None:
            d = n.body[0]
            first, last = lines[d.lineno - 1].encode()[:d.col_offset].decode(), lines[d.end_lineno - 1].encode()[d.end_col_offset:].decode()
            lines[d.lineno - 1:d.end_lineno] = [first + last] + [''] * (d.end_lineno - d.lineno)
    return '\n'.join(l.rstrip() for l in lines if l.strip())


@functools.cache
def imports(path):
    """The files of the people's and of the toolkit that a module imports, by its text."""
    out = set()
    for n in ast.walk(ast.parse(pathlib.Path(path).read_text(encoding='utf-8'))):
        names = [a.name for a in n.names] if isinstance(n, ast.Import) else [n.module] if isinstance(n, ast.ImportFrom) and n.module and not n.level else []
        for name in names:
            if name.split('.')[0] == 'toolkit':
                inside = [name.split('.')[1]] if '.' in name else [a.name for a in n.names] if isinstance(n, ast.ImportFrom) else []
                out |= {TOOLKIT / f'{i}.py' for i in inside if (TOOLKIT / f'{i}.py').exists()}
            elif _file(name.split('.')[0]):
                out.add(_file(name.split('.')[0]))
        if isinstance(n, ast.ImportFrom) and n.level:                       # within the toolkit
            inside = [n.module] if n.module else [a.name for a in n.names]
            out |= {pathlib.Path(path).parent / f'{i}.py' for i in inside if (pathlib.Path(path).parent / f'{i}.py').exists()}
    return frozenset(out)


def closure(paths):
    """Those files and all that they import, but for what is known by value."""
    out, todo = set(), list(paths)
    while todo:
        p = todo.pop()
        if p not in out:
            out.add(p)
            todo += () if p.stem in BY_VALUE else imports(p)
    return out


def code_hash(files):
    """Of the text of some files, each by its name."""
    h = hashlib.sha256()
    for p in sorted(files, key=lambda p: (p.parent.name, p.name)):
        if p.stem not in BY_VALUE and p != TOOLKIT / 'png.py':                # which draws nothing
            h.update(f'{p.name}\0{bare(p)}\0'.encode())
    return h.hexdigest()


@functools.cache
def files_of(piece):
    """All that it runs. A part named `w_…`, a thing's in the hand or a lock of hair, is marked by `weaponmarks.py`."""
    own = files_by_name(piece)
    if any("'w_" in bare(_file(n)) for n in own):
        own += ('weaponmarks',)
    return frozenset(closure([_file(n) for n in PAINTER + own]) | {_file('bake')})


@functools.cache
def _words(path):
    return frozenset(re.findall(r'\w+', bare(path)))


@functools.cache
def _look():
    """What `look.py` has by its name, its ramps and materials, and the names no other file says: one may be put together on the way."""
    has = {n: plain(v) for n, v in vars(look).items() if isinstance(v, tuple) and v and all(isinstance(c, str) and c.startswith('#') for c in v)}
    has |= {n: plain(vars(m)) for n, m in look.MATERIALS.items()} | {f'R {n}': plain(v) for n, v in look.R.items()}
    said = frozenset().union(*(_words(p) for d in (HERE, hook.MODELS) for p in d.glob('*.py') if p.name != 'look.py'))
    return has, [n for n in has if ' ' not in n and n not in said]


@functools.cache
def _drawn_by(piece):
    """(the code, the colours) of a piece: the ramps and materials its files speak of, by value."""
    files, (has, never) = files_of(piece), _look()
    said = frozenset().union(*(_words(p) for p in files if p.stem not in BY_VALUE), never)
    return code_hash(files), {n: has[n] for n in sorted(has) if n.removeprefix('R ') in said and (n[:2] != 'R ' or 'R' in said)}


def plain(v):
    """Numbers, words and lists of them alone, a number to a millionth."""
    if isinstance(v, dict):
        return sorted([str(k), plain(x)] for k, x in v.items())
    if isinstance(v, (tuple, list, np.ndarray)):
        return [plain(x) for x in v]
    if isinstance(v, (bool, str)) or v is None:
        return v
    return round(float(v), 6) + 0.0


@functools.cache
def _stand(piece, name, k):
    """How its body stands and holds it, and what else a model asks of the holds it may be in."""
    pose, point, hold = bake.pose_of(piece, name, k)
    its = plain(vars(hold)) + [plain(hold.origin())] if hold is not None and hold.a is not None else plain(vars(hold)) if hold is not None else None
    others = [[n, plain(bake.HOLDS[n].a)] for n in bake.HELD.get(piece, ()) if n in bake.HOLDS]
    return [plain(vars(pose)), point, its, bake.side_of(piece, name), name in bake.TWO, name.rstrip('0123456789') in bake.LOW, others]


@functools.cache
def _of(piece):
    return [*_drawn_by(piece), plain(bake.said_of(piece)), piece in hook.MODELLED, piece in hook._LAST, plain([bodies.BODIES[bake.BODY], bodies.Z]), bake.BODY in ('man_lean', 'giant') and bake.BODY]


def key(job):
    """What a picture of this process's body is drawn from, in twelve digits."""
    piece, name, k, _ = job
    return hashlib.sha256(json.dumps([_of(piece), job, _stand(piece, name, k)]).encode()).hexdigest()[:12]


# ---- what is kept
def name_of(job):
    """A picture among its piece's."""
    return ' '.join(map(str, job[1:]))


def path(home, job, key_):
    return KEPT / home / job[0] / f'{job[1]}_{job[2]}_{job[3]}.{key_}.npz'


def own_jobs():
    """What this process's body draws: its own pictures, and the lean man what all share."""
    return [j for j in bake.jobs() if bake.home(j[0], bake.BODY, j[1]) != 'any' or bake.BODY == 'man_lean']


def own_pieces():
    """[(whose, a piece)] of those."""
    return sorted({(bake.home(j[0], bake.BODY, j[1]), j[0]) for j in own_jobs()})


def _write(p, text):
    p.parent.mkdir(parents=True, exist_ok=True)
    new = p.with_name(f'{p.name}.{os.getpid()}')
    new.write_text(text)
    os.replace(new, p)


def table(name, rows):
    """Writes one of the composer's tables, `order.json`, `over.json` or `clear.json`, a line an entry, so a change shows which."""
    _write(HERE / name, json.dumps(rows, indent=0) + '\n')


def own_points():
    """Where what hangs on a body goes, in every frame of every clip, px from the ground point: on its neck, its belt and either shoulder; and
    `lrsh`, `llsh`, the lean man's shoulders on its chest, where what a hold shows is hung, since every body's hands hold a thing where his
    do. `legs`: which is the farther."""
    out = {}
    for c, clip in bake.CLIPS.items():
        for k, pose in enumerate(clip.poses):
            for f in FACES_:
                b = bake.Bones(pose, f)
                p = {n: bake.spot(b, n) for n in ('neck', 'belt', 'rsh', 'lsh')}
                for n, s in (('lrsh', 1), ('llsh', -1)):
                    p[n] = bake.screen(b.seg['chest'](bake.SHOULDER[s]))
                out[f'{c}_{k}_{f}'] = {n: [round(float(v), 3) for v in q] for n, q in p.items()} | {'legs': bake.anchors(pose, f)['legs']}
    return out


def index(pieces=None):
    """Names what is current of this process's body, of some pieces or of all: beside each piece's pictures `{"pose k facing": [key, before the body,
    over the chest, how near]}`, the key alone where it is not drawn. What is missing comes back."""
    by, missing = {}, []
    for j in own_jobs():
        if pieces is None or j[0] in pieces:
            by.setdefault((bake.home(j[0], bake.BODY, j[1]), j[0]), []).append(j)
    for (home, piece), jobs in by.items():
        d = KEPT / home / piece
        was = json.loads((d / 'index.json').read_text()) if (d / 'index.json').exists() else {}
        there = {e.name for e in os.scandir(d)} if d.exists() else ()
        now = {}
        for j in jobs:
            n, k = name_of(j), key(j)
            at = path(home, j, k)
            if at.name not in there:
                missing.append(j)
                now[n] = [k]
            elif was.get(n, [None])[0] == k and len(was[n]) > 1:
                now[n] = was[n]
            else:
                with np.load(at) as kept:
                    now[n] = [k, *(float(v) for v in kept['flags'])]
        _write(d / 'index.json', json.dumps(now))
    _write(KEPT / bake.BODY / 'points.json', json.dumps(own_points()))
    _write(KEPT / bake.BODY / 'pieces.json', json.dumps(own_pieces()))
    return missing


# ---- drawing
def _watch(files):
    """Notes every file of the people's that runs from here on, where Python can tell, but for those a key knows by value."""
    mon, seen = getattr(sys, 'monitoring', None), set()
    if mon is None:
        return lambda: set()

    def start(code, _):
        if code.co_filename.startswith(str(HERE)) and code.co_filename != str(HERE / 'store.py'):
            seen.add(pathlib.Path(code.co_filename))
        return mon.DISABLE
    if mon.get_tool(4) is None:
        mon.use_tool_id(4, 'people')
    mon.register_callback(4, mon.events.PY_START, start)
    mon.set_events(4, mon.events.PY_START)
    mon.restart_events()

    def stop():
        mon.set_events(4, 0)
        return {p for p in seen - files if p.stem not in BY_VALUE}
    return stop


def draw(job):
    """A picture, drawn now: and no file run that its key does not hold."""
    hook.FIELD.clear()                                                       # what another picture's builders left
    stop = _watch(files_of(job[0]))
    try:
        d = bake.draw(job)
    finally:
        more = stop()
    if more:
        raise ValueError(f'{job}: runs {sorted(p.stem for p in more)}, which its key does not hold (`files_by_name`)')
    if not d['img'][..., 3].any():                                           # what has nothing to show is nowhere: not in the corner of what it was drawn in
        d['box'] = np.array((0, 0, 1, 1), d['box'].dtype)
    return d


def pool(workers, *ready):
    """Processes that have all this loaded already, or that load it again where a system can't fork: then `ready`, a function and what it takes, has the rest."""
    return get_context('fork' if 'fork' in get_all_start_methods() else None).Pool(workers, *ready)


def _keep(job):
    try:
        d, k = draw(job), key(job)
        at = path(bake.home(job[0], bake.BODY, job[1]), job, k)
        at.parent.mkdir(parents=True, exist_ok=True)
        new = at.with_name(f'{at.name}.{os.getpid()}')
        with open(new, 'wb') as f:
            np.savez(f, **d)
        os.replace(new, at)
        for old in at.parent.glob(f'{job[1]}_{job[2]}_{job[3]}.*.npz'):        # one of each: an older one is another code's
            if old != at:
                old.unlink()
        return None
    except Exception as e:                                                   # the rest are drawn all the same
        return f'{job}: {type(e).__name__}: {e}'


def fill(jobs, workers=4, say=print):
    """Draws and keeps them, in so many processes. What failed comes back, each with its reason."""
    t, bad = time.time(), []
    if jobs:
        for home in {bake.home(j[0], bake.BODY, j[1]) for j in jobs}:
            (KEPT / home).mkdir(parents=True, exist_ok=True)
        with pool(workers) as them:
            for n, e in enumerate(them.imap_unordered(_keep, jobs, chunksize=4), 1):
                bad += [e] if e else []
                if n % 2000 == 0:
                    say(f'{bake.BODY}: {n} of {len(jobs)} after {time.time() - t:.0f} s', flush=True)
    return bad


# ---- of any body, from any process
def _run(body, *args):
    return subprocess.Popen([sys.executable, '-B', '-W', 'ignore', str(HERE / 'store.py'), *args], env={**os.environ, 'BODY': body}, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)


def current(which=tuple(bodies.BODIES), *args):
    """Has each body's own process name what is current, drawing nothing unless `args` say so. What each said comes back."""
    runs = {b: _run(b, *(args or ('count',))) for b in dict.fromkeys(('man_lean',) + tuple(which))}
    said = {b: r.communicate()[0] for b, r in runs.items()}
    if any(r.returncode for r in runs.values()):
        raise SystemExit('\n'.join(s for b, s in said.items() if runs[b].returncode))
    forget()
    return said


def run(body, *args):
    """One body's process, asked for something of its own: what it said."""
    r = _run(body, *args)
    said = r.communicate()[0]
    if r.returncode:
        raise SystemExit(said)
    forget()
    return said


def forget():
    """What has been read of any index, for another to have been written."""
    _index.cache_clear(), points.cache_clear(), picture.cache_clear()


@functools.cache
def _index(home, piece):
    return json.loads((KEPT / home / piece / 'index.json').read_text())


def pieces_of(which=tuple(bodies.BODIES)):
    """[(whose, a piece)] of all that some bodies' processes draw, as each last said: ask `current` first."""
    return [tuple(hp) for b in which for hp in json.loads((KEPT / b / 'pieces.json').read_text())]


def pictures(home, piece, drawn=False):
    """{picture: its key} of a piece on one body, or on all that share it; of those alone that are drawn."""
    out = {}
    for n, its in _index(home, piece).items():
        if len(its) > 1 or not drawn:
            pose, k, facing = n.split()
            out[piece, pose, int(k), facing] = its[0]
    return out


def key_of(job, body):
    """A picture's key, drawn or not, as its body's process last named it."""
    return _index(bake.home(job[0], body, job[1]), job[0])[name_of(job)][0]


def _entry(job, body):
    home = bake.home(job[0], body, job[1])
    try:
        its = _index(home, job[0])[name_of(job)]
    except (KeyError, FileNotFoundError):
        its = []
    if len(its) < 2:
        raise FileNotFoundError(f'{home}/{job} is not drawn yet')
    return home, its


def flags(piece, pose, k, facing, body):
    """Of a picture: whether it is before the body, whether over what is on the chest, and how near it is."""
    return _entry((piece, pose, k, facing), body)[1][1:]


@functools.lru_cache(maxsize=6000)
def picture(piece, pose, k, facing, body):
    home, (key_, *_) = _entry((piece, pose, k, facing), body)
    with np.load(path(home, (piece, pose, k, facing), key_)) as d:
        return {n: d[n] for n in d.files}


@functools.cache
def points(body):
    return json.loads((KEPT / body / 'points.json').read_text())


def main():
    args = dict(a.split('=', 1) for a in sys.argv[1:] if '=' in a)
    pieces = args['pieces'].split(',') if 'pieces' in args else None
    if 'family' in args:
        import library                                                       # which asks this file what there is
        pieces = {p for h, p in own_pieces() if library.family_of(h, p) == args['family']}
    missing = index(pieces)
    if 'list' in args:
        listed = {tuple(j) for j in json.loads(pathlib.Path(args['list']).read_text())}
        missing = [j for j in missing if j in listed]
    if 'count' in sys.argv:
        print(f'{bake.BODY}: {len(missing)} to draw')
        return
    t = time.time()
    bad = fill(missing, int(args.get('jobs', 4)))
    if missing:
        index(pieces)
    print(f'{bake.BODY}: {len(missing) - len(bad)} drawn in {time.time() - t:.0f} s')
    if bad:
        sys.exit('\n'.join([f'{len(bad)} not drawn'] + bad[:40]))


if __name__ == '__main__':
    main()
