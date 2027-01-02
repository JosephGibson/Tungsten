"""What is of metal on a coat's cuff: a braid round its upper edge and another at its mouth, the Assize's eagle on the outer side, two buttons behind. A
cuff is dyed cloth, so these are a picture of their own over it, in the wearer's metal: brass on a priest, iron on a hired blade."""
import exact
import bare_arm as A_
from cloth import *
MET = look.METAL
N_ = len(MET)
TONE = {'d': MET[max(N_ - 5, 0)], 'g': MET[N_ - 3], 'h': MET[N_ - 2], 'w': MET[N_ - 1], 'k': MET[0]}
# wings raised, one head turned aside
EAGLE = {9: ('h.......h', 'gh..wh.hg', 'dghhhhhgd', '.dgghggd.', '...dgd...'), 7: ('h.....h', 'gh.wh.g', 'dghhhgd', '.dghgd.', '..dgd..'), 5: ('h.w.g', 'ghhhd', '.ghd.', '..d..')}
OUT_ = [int(marks.OUT[i:i + 2], 16) for i in (1, 3, 5)]

for d_ in 'rl':
    adds('limb', f'cuff_trim_{d_}')


def trim(E):
    fr = E.frame
    own = fr.hit & np.isin(fr.part, [i for i, n in enumerate(fr.names) if n.split('#')[0] == 'sc_cuff'])
    inked = exact.total(np.abs(E.img[..., :3].astype(int) - OUT_), -1) == 0
    lum = exact.middle(E.img[..., :3].astype(float), -1)
    keep = np.zeros(own.shape, bool)
    if own.any():
        full = [n for n in fr.names if n.split('#')[0] == 'sc_cuff'][0]
        k, a = np.full(own.shape, 9.0), np.zeros(own.shape)
        k[own], a[own] = FIELD[full]['k'](fr.point[own]), FIELD[full]['a'](fr.point[own])
        out = own & ~inked & (exact.by(fr.normal, np.array(sdf.TOWARD)) > .12)
        top, low = out & (k < A_.CUFF + .085), out & (k > A_.MOUTH - .040)
        cloth = [exact.middle([int(c[i:i + 2], 16) for i in (1, 3, 5)]) for c in look.CLOTH]
        step = np.argmin(np.abs(lum[..., None] - np.array(cloth)), -1)                    # as lit as the cloth under it, a step up its own ramp
        tone = np.clip(np.round(step / (len(cloth) - 1) * (N_ - 1) + .4), 1, N_ - 1).astype(int)
        tone = np.where(top & (k > A_.CUFF + .052), np.maximum(tone - 2, 0), np.where(top, np.minimum(tone + 1, N_ - 1), tone))      # raised: its lower edge in shade
        for y, x in zip(*np.nonzero(top | low)):
            E.img[y, x, :3] = [int(MET[tone[y, x]][i:i + 2], 16) for i in (1, 3, 5)]
        keep = top | low
        found = [E.find('sc_cuff', k=((A_.CUFF + A_.MOUTH) / 2 + .025, 5.6), a=(a_, 1.6)) for a_ in (1.02, .60, .22)]      # on the outer side, as near ahead as it is seen from here
        at = max((f for f in found if f), key=lambda f: f[1], default=None)
        if at and at[1] > .34:
            w = 9 if at[1] > .72 else 7 if at[1] > .50 else 5
            E.stamp(at[0], EAGLE[w], TONE)
        for q in (.36, .70):
            b = E.find('sc_cuff', k=(A_.CUFF + q * (A_.MOUTH - A_.CUFF), 5.6), a=(-.95, 1.6))
            if b and b[1] > .45:
                E.stamp(b[0], ('hg', 'gd'), TONE, middle=(.5, .5))
    gone = ~(keep | E.set)
    E.img[gone], E.nrm[gone], E.glow[gone] = 0, 0, False


for d_ in 'rl':
    ends(f'cuff_trim_{d_}')(trim)
