"""The bodies: each a row of numbers over one skeleton. Every garment, belt
and plate follows them; no model is drawn for one.

`z` the heights the girth is given at, `x` and `y` how many times the lean
man's width and depth the body has there; `arm`, `leg` a limb's thickness at
its root, its middle joint and its end; `hem` how far a skirt stands off the
legs, `fold` how deep loose cloth falls; `bust` (out, ahead, up, radius);
`paunch` (ahead, up, radius); `stoop` how far the chest hangs forward, in every
pose; `legs` how long the legs are, which is how a woman is shorter than a man:
her head, hands and clothes are drawn at full size; `wide` how far apart the
legs stand, `belly` how much farther ahead a hand laid on it is, `apart` how
much farther from its side one hangs, `head` the head's size, `scale` how many
times 42 px the whole is drawn at, its texels as everyone's.
"""
Z = (18.0, 20.6, 23.2, 26.0, 29.0, 31.8, 33.4, 34.4)
ONE = (1.0,) * 8
BODIES = {
    'man_lean': dict(x=ONE, y=ONE),
    'woman_lean': dict(x=(1.13, 1.12, .86, .80, .84, .845, .90, .94), y=(1.10, 1.06, .88, .84, .88, .88, .93, .96), arm=(.82, .80, .84), leg=(1.02, .94, .92), hem=1.02, legs=.89, apart=.35,
                       bust=(1.35, 1.20, 28.9, 1.45)),
    'man_heavy': dict(x=(1.22, 1.30, 1.44, 1.38, 1.22, 1.16, 1.10, 1.04), y=(1.24, 1.30, 1.36, 1.32, 1.24, 1.16, 1.10, 1.04), arm=(1.30, 1.22, 1.08), leg=(1.22, 1.14, 1.06), hem=1.24, fold=.85,
                      paunch=(2.35, 25.0, 2.75), belly=1.75, apart=.45),
    'woman_heavy': dict(x=(1.46, 1.50, 1.40, 1.26, 1.07, .92, .95, .98), y=(1.42, 1.50, 1.58, 1.44, 1.20, .98, .98, .99), arm=(1.13, 1.17, .92), leg=(1.36, 1.18, 1.04), hem=1.30, legs=.89, fold=.85,
                        bust=(1.50, 1.45, 28.0, 1.85), paunch=(2.15, 24.0, 2.75), belly=1.85, apart=1.05),
    'gaunt': dict(x=(.88, .86, .74, .76, .84, .89, .92, .94), y=(.84, .82, .68, .72, .80, .84, .90, .94), arm=(.68, .68, .76), leg=(.76, .78, .84), hem=.84, fold=1.5, stoop=.15, belly=-.45),
    'giant': dict(x=(1.30, 1.34, 1.38, 1.42, 1.46, 1.46, 1.30, 1.10), y=(1.28, 1.30, 1.34, 1.36, 1.40, 1.38, 1.24, 1.10), arm=(1.45, 1.36, 1.30), leg=(1.36, 1.32, 1.26), hem=1.30,
                  head=.86, wide=1.25, scale=1.375),
}
