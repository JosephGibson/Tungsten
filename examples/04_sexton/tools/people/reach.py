"""Whether a clip or a hold asks a limb to be longer than it is, on any body.

    python3 -B tools/people/reach.py

Every frame of a body and every pose of an arm that has a picture is solved on
all six. Where a hand or a foot is asked farther out than its limb goes it
stops short of what it holds or stands on: `LINE` is how far is still less than
a texel. `SEEN` are those past it in the accepted people, which stay as they are.
"""
import json
import os
import subprocess
import sys

LINE = .25
SEEN = {('giant', 'M.slam3-'): .52}                                        # a maul of ordinary size, let down between the champion's feet


def asked():
    """(what asks it, by how much) of this process's body, units."""
    from bake import CLIPS, LEFTS, POSES, Bones, jobs, kind_of, side_of
    poses = {}
    for piece, name, k, _ in jobs(('se',)):
        kind = kind_of(piece)
        if kind == 'body':
            poses[f'{name} {k}'] = CLIPS[name].poses[k]
        elif kind in ('limbs', 'held'):
            s = side_of(piece, name)
            poses[f'left {name}' if s < 0 and (name in LEFTS or name[-1].isdigit()) else name] = POSES[s][name][0]
    return {n: round(float(Bones(p, 's').short), 3) for n, p in poses.items()}


def main():
    import bodies
    if len(sys.argv) > 1:
        print(json.dumps(asked()))
        return 0
    runs = {b: subprocess.Popen([sys.executable, '-B', __file__, 'one'], env={**os.environ, 'BODY': b}, stdout=subprocess.PIPE, text=True) for b in bodies.BODIES}
    bad = 0
    for b, run in runs.items():
        got = json.loads(run.communicate()[0])
        past = {n: v for n, v in got.items() if v > SEEN.get((b, n.removeprefix('left ')), LINE)}
        bad += len(past)
        far = max(got, key=got.get)
        print(f'{b}: {len(got)} poses, {len(past)} past a limb\'s length', *(f'{n} by {v}' for n, v in past.items()), f'(the farthest {far}, by {got[far]})')
    return bool(bad)


if __name__ == '__main__':
    sys.exit(main())
