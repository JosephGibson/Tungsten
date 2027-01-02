"""What the game calls the painter's pictures: one function, and no name for two
of them. `people.md` has the pieces' names, and the kit's `pieces` asks for a
picture by what its body shows, so a name is built from that:

- a body's frame, its trunk: `p_<body>_<clip>_<facing>_<n>`;
- what goes along with the body: `p_<piece>_<body>_<clip>_<facing>_<n>`, and
  without the body where all but the champion share it;
- what hangs on a point: `p_<piece>_<body>_<facing>_<turn>`;
- a limb, and what is in a hand: `p_<piece>_<body>_<pose>_<facing>`.

A stance of a fight is a clip of its own, and the breath of someone waiting its
second frame. What moves by itself has `_<n>` after all that in every hold, so a
picture that stands for three has three names.

    BODY=giant python3 -B tools/people/names.py

prints the names of all that a body draws, one a line.
"""
import bake

MARKS = (('^', '_clear'), ('-', '_small'), ('+', '_breath'), ('~', '_west'))      # clear of a Warden's shoulders; of ordinary size in the champion's hands; waiting; the other way about
TURNS = {'censer': (0, 1, 2, 3), 'lung': (0, 0, 1, 2, 3, 3, 2, 1)}              # which picture each of its turns shows: eight of a breath's 280 ms, as the kit's `loop` has one time for all
SECONDS = {'censer': .21, 'lung': .28}
HOLLOW = {f'face_{s}_gaunt': f'face_{s}_hollow' for s in ('man', 'woman')}   # `p_face_man_gaunt` would be the plain face as the gaunt body has it, which the kit asks for first
LOOSE = .085                                                               # and each of loose lightning's


def word(pose):
    """A pose, a turn or a hold as a part of a name."""
    name = pose.lower().replace('.', '_')
    said = ''.join(w for m, w in MARKS if m in name)
    for m, _ in MARKS:
        name = name.replace(m, '')
    return name + said


def frame(clip, k):
    """(the clip, its frame) of a picture of the body, as the game has them."""
    if clip != 'fight':
        return clip, k
    stance = bake.FIGHT[k]
    return word(stance.replace('+', '')), int('+' in stance)


def turns_of(piece):
    """Which of its pictures each turn of what moves by itself shows, or None."""
    plain = piece.removesuffix('_l').removeprefix(bake.XL)
    return TURNS.get(piece) or ((0, 1, 2) if piece in bake.HELD and plain in bake.BEATS else None)


def sprite(piece, home):
    """How the names of a piece's pictures start, on one body or, `any`, on all that share them."""
    piece = HOLLOW.get(piece, piece)
    return f'p_{home}' if piece == 'trunk' else f'p_{piece}' if home == 'any' else f'p_{piece}_{home}'


def tail(job):
    """What a picture's names end in, its turn left out."""
    piece, pose, k, facing = job
    kind = bake.kind_of(piece)
    if kind == 'body':
        clip, n = frame(pose, k)
        return f'{clip}_{facing}_{n}'
    return f'{facing}_{word(pose)}' if kind in ('hung', 'pads') else f'{word(pose)}_{facing}'


def sheets(job, home):
    """The sheets a picture may lie on, from that of all its piece's pictures down to that of its facing alone: each is the start of its name."""
    piece, _, _, facing = job
    kind, said = bake.kind_of(piece), tail(job).split('_')
    last = len(said) - 2 if kind == 'body' else 0 if kind in ('hung', 'pads') else len(said) - 1       # where its facing is said
    deep = last + 1 if last + 1 < len(said) or turns_of(piece) else last                                # a name goes on past its sheet's
    ids = ['_'.join([sprite(piece, home), *said[:i]]) for i in range(deep + 1)]
    return ids[-1:] if piece == 'trunk' else ids                                                       # a body's own points are lists, one a frame: short ones


def names(job, home):
    """Every name of a picture: one, or one for each turn it stands for."""
    piece, pose, k, _ = job
    name, turns = f'{sprite(piece, home)}_{tail(job)}', turns_of(piece)
    if turns is None:
        return [name]
    drawn = bake.SMOKES.get(piece) or bake.beats(piece, pose)
    return [f'{name}_{n}' for n, i in enumerate(turns) if i % drawn == k]


if __name__ == '__main__':
    import store
    for j in store.own_jobs():
        print(*names(j, bake.home(j[0], bake.BODY, j[1])), sep='\n')
