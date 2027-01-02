"""What someone who works carries on their belt: three pouches of three sizes, each with a flap under a buckled strap, and across the small of the back a roll of tools with two handles out of it."""
import exact
from lib_load import *
made(kt_tan=M(look.LEATHER, 2.2, 5.3, .05, 1.1), kt_body=M(look.LEATHER, 1.0, 3.6, .05, 1.1), kt_dark=M(SOOT, 1.2, 4.6, .05, 1.1, gloss=.3), kt_roll=M(SACK, 1.2, 4.3, .06, 1.6), kt_pale=M(SACK, .8, 3.8, .06, 1.6),
     kt_loop=M(look.LEATHER, 1.4, 3.6, .04, 2.0), kt_haft=M(WOOD, 2.0, 5.3, .04, 1.6))

# round from ahead to their right, how wide, high and deep (halves), of what, and its flap
POUCHES = dict(mid=(35, 1.5, 1.8, .8, 'kt_body', 'kt_tan'), small=(-24, 1.05, 1.35, .6, 'kt_body', 'kt_tan'), big=(-138, 1.95, 2.2, .85, 'kt_pale', 'kt_tan'))


@draws(Person, 'kit')
def kit(self):
    self.bags, up, flat = {}, np.array(self.b.seg['hips'].m)[:, 2], lying(self)
    for name, (turn, a, b, d, body, flap) in POUCHES.items():
        top, way = round_hips(self, -96 if flat and name == 'big' else turn, BELT_Z - .7, d * .75)
        o = self.bags[name] = Own(self, 'kit', top - up * b, way, up)
        o.size, o.name = (a, b, d), name
        o.part('kt_bag', lambda u, v, w, a=a, b=b, d=d: slab(u * (1 + .05 * v / b), v, w - .12 * (1 - v / b), a, b, d + .1, .5) * .9, body, r=b + a)
        o.part('kt_flap', lambda u, v, w, a=a, b=b, d=d: np.maximum(slab(u, v - .45 * b, w, a + .14, .62 * b, d + .26, .4), (-.05 * b + .45 * b * exact.sq(u / a) - v) * .8) * .9, flap, (0, .4 * b, 0), b + a)
        for k in SIDES:
            o.part('kt_loop', lambda u, v, w, k=k, a=a, b=b, d=d: slab(u - k * .6 * a, v - b - .3, w + d * .3, .42, .6, .32, .12), 'kt_loop', (k * .6 * a, b + .5, 0), 1.2)
    if flat:
        self.roll = None
        return self
    c, way = round_hips(self, 167, BELT_Z - 1.9, .8)
    o = self.roll = Own(self, 'kit', c, way, up)
    tube = lambda v, w, r: np.sqrt(exact.sq(v) + exact.sq(w)) - r
    o.part('kt_roll', lambda u, v, w: np.maximum(tube(v, w, 1.05), np.abs(u) - 1.95) * .9, 'kt_roll', r=2.4)
    for k in SIDES:
        o.part('kt_tie', lambda u, v, w, k=k: np.maximum(tube(v, w, 1.22), np.abs(u - k * 1.05) - .3) * .9, 'kt_loop', (k * 1.05, 0, 0), 1.4)
        o.part('kt_loop', lambda u, v, w, k=k: slab(u - k * 1.05, v - 1.25, w + .3, .42, .65, .3, .1), 'kt_loop', (k * 1.05, 1.4, 0), 1.1)
    o.part('kt_haft', lambda u, v, w: np.maximum(tube(v + .15, w - .1, .45), np.abs(u - 2.7) - 1.05) * .9, 'kt_haft', (2.7, 0, 0), 1.3)
    o.part('kt_iron', lambda u, v, w: np.maximum(tube(v - .62, w - .05, .2), np.abs(u - 2.4) - .75) * .9, 'steel', (2.4, .6, 0), 1.0)
    return self


joined('kt_roll', 'kt_tie')


@paints('kt_bag')
def _(P):
    u, v = P.field('u'), P.field('v')
    P.dark(v < -1.2 + .25 * exact.sin(u * 2.1), .8)                                    # greasy where it is handled and set down


@paints('kt_roll')
def _(P):
    u, v, w = P.field('u'), P.field('v'), P.field('w')
    end = np.abs(u) > 1.86
    r = np.sqrt(exact.sq(v) + exact.sq(w))
    P.dark(end & (((r * 2.4 + exact.angle(v, w) / (2 * math.pi)) % 1) < .5), 1.6)     # rolled up: a spiral at its end
    P.dark(~end & (np.abs(exact.angle(v, w) + .5) < .16), 1.4)                        # and the edge it stops at


# upright they are set texel by texel, each as it is seen from where it faces: the light from the upper left, the leather's flap over a darker body
LOOK = {**dict(zip('kqlmno', look.LEATHER)), **dict(zip('zurst', SACK)), **dict(zip('gabcd', (B6, B5, B4, B3, B2))), **dict(zip('Wwxy', WOOD[:1:-1])), 'h': S7, 'j': S5}
M_FRONT = ('..mn....mn..',
           '..mn....mn..',
           '..ll....ll..',
           '.oooooooonm.',
           'oonnnnnnnnml',
           'onnnnqqnnnml',
           'onnngaabnnml',
           'onnna##bnmml',
           'nnnna#cbnmml',
           '#onnbbbcnml#',
           'm##omqqmo##l',
           'mmm##qq##mll',
           'mmmmmmmmmllq',
           'mmmmmmmllllq',
           '.mmmllllllq.')
M_LEFT = ('..mn...mn...',
          '..mn...mn...',
          '..ll...ll...',
          '.oooooooomll.',
          'oonnnnnnnmmll',
          'onnnqqnnnmlll',
          'onngaabnnmlll',
          'onna##bnnmllq',
          'nnna#cbnmmllq',
          '#onbbbcnm#lq#',
          'm##mqqo##m##q',
          'mmm#qq#mmlqqq',
          'mmmmmmmmmlqqq',
          'mmmmmmmllqqqq',
          '.mmmlllllqqq.')
M_RIGHT = ('..mn.mn....',
           '..mn.mn....',
           '..ll.ll....',
           '.oooooonm..',
           'onnnonnnml.',
           'onnnonqqml.',
           'onnnogabll.',
           'nnnnoa#bll.',
           'nnnnna#cll.',
           '#on#nbbcl#.',
           'm##m#qqm#l.',
           'mmmmm#q#ll.',
           'mmmmmmmmlq.',
           'mmmmmmlllq.',
           '.mmmlllqq..')
S_FRONT = ('..mnl...',
           '..mnl...',
           '.ooooom.',
           'oonnnnml',
           'onngabml',
           'nnnabcml',
           '#onbcml#',
           'm##nm##l',
           'mmm##mll',
           'mmmmlllq',
           '.mmlllq.')
S_SIDE = ('..mnl..',
          '..mnl..',
          '.ooonm.',
          'onnnnml',
          'onnnnga',
          'nnnnmbc',
          '#onnmm#',
          'm#####l',
          'mmmmlll',
          'mmmlllq',
          '.mlllq.')
B_LEFT = ('...mn....mn....',
          '...mn....mn....',
          '..ooooooooonl..',
          '.oonnnnnnnnmll.',
          'onnqonnnnqonmll',
          'onnqonnnnqonmll',
          'onnqonnnnqonmlq',
          'nnnqonnnnqommlq',
          'nnmgbnnnngbmllq',
          '#omabmoomabml##',
          's##qm####qm##uu',
          'tss##srr##ruuuu',
          'ssssrrrrrrruuuu',
          'ssrrrrrrrrruuuu',
          'srrrrrrrrruuuuu',
          '.rrrrrrrruuuuu.')
B_EDGE = ('...mn..',
          '...mn..',
          '.ooonm.',
          'onnnnml',
          'onnnnml',
          'onnnnml',
          'onnnmml',
          'nnnnmml',
          'gnnmmll',
          'bommml#',
          '###m##u',
          'tsr##uu',
          'ssrrruu',
          'srrrruu',
          'srrruuu',
          '.rruuu.')
R_SIDE = ('...mn......mn........',
          '...mn......mn........',
          '.tttmntttttmnttt.....',
          'ttttmnttttsmnssthhj..',
          'tsssmnssssrmnsss#####',
          'ssssmlrrrrrmlsrrabwwx',
          'srrroorrrrroorrrbcxxy',
          'rrrrnlrruuunlruu#cyy.',
          '.uuuqluuuuuqluu......')
R_34 = ('..mn...............',
        '..mn.....mn........',
        '.tmnttt..mn........',
        'tttmnttttmnt.......',
        'tssmnttttmnttt.....',
        'ssslmsssslmtuurt...',
        'srroossssmntusturr.',
        'rrrnlrrrrootutushh.',
        '.uuqlrrrrnlsuttabww.',
        '....uuuuuqlsruubcwxx',
        '.........uu.ssrr#xxy')
R_END = ('..mn...',
         '..mn...',
         '.tttts.',
         'tuuuurs',
         'tusWwur',
         'tuswxur',
         'truuysu',
         'srrrsru',
         '.srruu.')
# what is seen from where, the far ones first: which, how it looks, and the cell its middle falls on (a pouch's is the middle of its top)
SEEN = dict(s=(('small', S_FRONT, (3.5, 2)), ('mid', M_LEFT, (6, 3))), se=(('small', S_SIDE, (3, 2)), ('mid', M_FRONT, (5.5, 3))), e=(('roll', R_END, (3, 5)), ('mid', M_RIGHT, (5, 3))),
            ne=(('big', B_EDGE, (3, 2)), ('roll', R_34, (7, 5.5))), n=(('roll', R_SIDE, (7.5, 5)), ('big', B_LEFT, (7, 2))))


@ends('kit')
def _(E):
    T, s = Lay(E), E.s
    if E.name == 'lying':
        for name, o in s.bags.items():
            a, b, d = o.size
            P = o.at(0, .1 * b, d + .3)
            x, y = T.at(P)
            if seen_from(o.w) > .3 and 0 <= int(y) < T.h and 0 <= int(x) < T.w and T.near[int(y), int(x)] < exact.by(P, TOWARD_) + 1.1:
                E.stamp((x, y), ('gab', 'a#b', 'bcc') if name != 'small' else ('ga', 'bc'), {**LOOK, '#': look.OUT})
        return
    T.near[np.char.startswith(T.names.astype(str), 'kt_')] = -1e9
    for name, rows, cell in SEEN[E.facing]:
        o = s.roll if name == 'roll' else s.bags[name]
        P = o.c if name == 'roll' else o.at(0, o.size[1], 0)
        w, h = max(map(len, rows)), len(rows)
        T.stamp(T.at(P), rows, LOOK, P, slack=1.6, n=ball_out(w / 2, h / 2, w * .62, h * .7), middle=cell, cut=True)
    T.inked(1.8)
