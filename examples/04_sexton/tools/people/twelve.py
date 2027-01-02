"""Twelve pictures that every check draws, whatever the keys say: one of each
kind of layer, on three bodies. Their SHA-256 stand here, so a build finds out
where the painter draws otherwise, on another machine or after a change that no
sheet has met yet.

    python3 -B tools/people/twelve.py [write]

draws them by one worker and by four, and fails where one is not itself; `write`
takes what it drew as what it should.
"""
import hashlib
import json
import os
import pathlib
import subprocess
import sys

HERE = pathlib.Path(__file__).resolve().parent
LISTED = HERE / 'twelve.json'                                              # {body: {'piece pose k facing': SHA-256}}
WORKERS = (1, 4)


def sha(d):
    """Of a picture as it is drawn: its texels, where it stands, and the point it hangs from to a millionth of a px."""
    h = hashlib.sha256()
    for k in ('img', 'nrm', 'glow'):
        h.update(f'{k} {d[k].shape} '.encode() + d[k].tobytes())
    h.update(json.dumps([d['box'].tolist(), [round(float(v), 6) + 0.0 for v in d['at']]]).encode())
    return h.hexdigest()


def _drawn(job):
    import store
    return sha(store.draw(job))


def _mine():
    """This process's body's: {a count of workers: {picture: SHA-256}}."""
    import store
    jobs = [(p, n, int(k), f) for p, n, k, f in map(str.split, json.loads(LISTED.read_text())[os.environ['BODY']])]
    out = {}
    for w in WORKERS:
        with store.pool(w) as pool:
            out[w] = {' '.join(map(str, j)): s for j, s in zip(jobs, pool.map(_drawn, jobs, chunksize=1))}
    return out


def draw():
    """{body: {a count of workers: {picture: SHA-256}}}, a process a body, side by side."""
    runs = {b: subprocess.Popen([sys.executable, '-B', str(HERE / 'twelve.py'), 'mine'], env={**os.environ, 'BODY': b}, stdout=subprocess.PIPE, text=True) for b in json.loads(LISTED.read_text())}
    said = {b: r.communicate()[0] for b, r in runs.items()}
    if any(r.returncode for r in runs.values()):
        sys.exit('the twelve pictures are not drawn, as said above')
    return {b: {int(w): s for w, s in json.loads(s).items()} for b, s in said.items()}


def check():
    """What is not as it should be, a line each."""
    want, got = json.loads(LISTED.read_text()), draw()
    return [f'{b}: {j} by {w} worker{"s" * (w > 1)} is {got[b][w][j][:12]} and not {s[:12]}' for b in want for w in WORKERS for j, s in want[b].items() if got[b][w][j] != s]


def main():
    if 'mine' in sys.argv:
        print(json.dumps(_mine()))
    elif 'write' in sys.argv:
        LISTED.write_text(json.dumps({b: by[1] for b, by in draw().items()}, indent=2) + '\n', encoding='utf-8')
    elif bad := check():
        sys.exit('\n'.join(['the painter draws otherwise:'] + bad))


if __name__ == '__main__':
    main()
