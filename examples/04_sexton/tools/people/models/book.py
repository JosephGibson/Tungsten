"""A great breviary on a short chain at the right hip: oxblood boards with brass corners and a clasp, a skull in bone let into the cover, its pages pale; and two ribbons round the board,
each under a flat seal of old dark wax, run out unevenly and struck with a ring."""
from lib_load import *
made(bo_cover=M(OX, .4, 3.4, .06, 1.2))

AT = 40                                                                         # how far round it hangs
# the book by hand, as it is seen from where it faces: square, turned to the left so that its fore edge shows, turned to the right so that its spine does, and the spine alone. The top link is
# its own. Hide A to E, brass g a b c d, pages P Q R T, bone W V U with its sockets in ink, ribbon r s t, wax 1 to 3 with the ring struck in it 4, chain h m j
SQUARE = ('......hm.........',
          '.....h..j........',
          '.....h..j........',
          '..CBBBBjBBBBBBBC.',
          '.PPQPPPQPPQPPQPRD',
          '.PQPQQPQQPQQPQQRD',
          '.QRQQQRQQQRQQQRTD',
          'gabAAAAAAAAAAAabc',
          'abBBAAABBBBBBBBcd',
          'bBDDDDDDDDDDDDDBC',
          'ABDCCCWWWVVECCDBC',
          'ABDACWWWUVVUECDBC',
          'ABACWWWVUVVVUEDBC',
          'ABDCW##VVV##UEabc',
          'ABDCV###V###UEgab',
          'ABDCVV##V##UUEabc',
          'BBDCUV#V#V#UUEDBC',
          'BBDCEUVV#VVUEEDBC',
          'BBDCCEW#V#UEECDCC',
          'BBDCCEV#V#UECCDCC',
          'ABDCCCEVUUECCCDCC',
          'ABDDDDDDDDDDDDDCC',
          'aBBBrsBBDDCrsCCbc',
          'gabBrsBBDDCrsCbcd',
          'bbcCrsCCCCCrsCcdd',
          '...122.....rs....',
          '..224422...rt....',
          '.2242242..1221...',
          '.2242242.122442..',
          '..224423.2242242.',
          '...23.3...242242.',
          '.........2224423.',
          '..........23.33..')
LEFT = ('.....hm...........',
        '....h..j..........',
        '....h..j..........',
        '......CBjBBBBBBBBC',
        '....PPQPPQPPQPPQPD',
        '..PQPQQPQQPQQPQQPD',
        '.PQQRQQRQQRQQRQQQD',
        'gabAAAAAAAabcPRPQD',
        'abBBAAABBBBcdPRPQD',
        'bBDDDDDDDDDBCPRPQD',
        'ABDCCWWVVEDBCPRPQD',
        'ABDAWWUVVUDBCPRPQD',
        'ABAWWVUVVUDBCPTPQD',
        'ABDW#VVV#UDabbbbcD',
        'ABDV##V##UDgaaaabc',
        'ABDV##V##UDabbbbcD',
        'BBDUVV#VUUDBCPTPQD',
        'BBDEUV#VUEDBCPTPQD',
        'BBDCW#V#UEDBCQTRQD',
        'BBDCV#V#UEDCCPRPQD',
        'ABDCEVUUECDCCPRPQD',
        'ABDDDDDDDDDCCPRPQD',
        'aBBrsBDDCrsbcPRPQD',
        'gabrsBBCCrscdPRPD.',
        'bbcrsCCCCrsdd#PD..',
        '..122....rs.......',
        '.224422..rt.......',
        '2242242..1221.....',
        '2242242.122442....',
        '.224423.2242242...',
        '..23.3...242242...',
        '........2224423...',
        '.........23.33....')
RIGHT = ('.......hm.........',
         '......h..j........',
         '......h..j........',
         'CBBBBBBBjBBBBBC...',
         'DPPQPPQPPQPPQPC...',
         'BDPQQPQQPQQPQQPC..',
         'BBDQQRQQRQQRQQRQC.',
         'ABCEgabAAAAAAAabc.',
         'ABCEabBAAABBBBBcd.',
         'aabcbBDDDDDDDDDBC.',
         'ABCEABDCCWWVVEDBC.',
         'ABCEABDCWWUVVUDBC.',
         'ABCEABDWWVUVVUDBC.',
         'aabcABDW#VVV#Uabc.',
         'ABCEABDV##V##Ugab.',
         'ABCEABDV##V##Uabc.',
         'ABCEBBDUVV#VUUDBC.',
         'aabcBBDEUV#VUEDBC.',
         'ABCEBBDCW#V#UEDCC.',
         'ABCEBBDCV#V#UEDCC.',
         'ABCEABDCEVUUECDCC.',
         'aabcABDDDDDDDDDCC.',
         'ABCEaBBrsBDDCrsbc.',
         '.BCEgabrsBBCCrscd.',
         '..CEbbcrsCCCCrsdd.',
         '.....122.....rs...',
         '....224422...rt...',
         '...2242242..1221..',
         '...2242242.122442.',
         '....224423.2242242',
         '.....23.3...242242',
         '...........2224423',
         '............23.33.')
SPINE = ('...hm...',
         '..h..j..',
         '..h..j..',
         '.CBBjBC.',
         'DPQPPQPb',
         'DQRQQRQb',
         'ABBBCCCD',
         'BBBCCCDD',
         'aaabbbcd',
         *('ABBBCCCD', 'BBBCCCDD', 'BBBCCCDD', 'aaabbbcd') * 3,
         'ABBBCCCD',
         'BBBCCCDD',
         '.CCCCDD.',
         '...rs...',
         '..122...',
         '.22442..',
         '.24224..',
         '.22442..',
         '..23.3..')
# on the ground beside someone who lies: its cover up and its foot toward whoever looks, the seals flat before it
DOWN_IT = ('gabAAAAAAAAAAAabc',
           'abBBAAABBBBBBBBcd',
           'bBDDDDDDDDDDDDDBC',
           'ABDCCWWWWVVUECDBC',
           'ABDCWWWVUVVVUEDBC',
           'ABDCW##VVV##UEabc',
           'ABDCV###V###UEgab',
           'BBDCUV#V#V#UUEabc',
           'BBDCEUVV#VVUEEDBC',
           'BBDCCEW#V#UEECDCC',
           'ABDCCEV#V#UECCDCC',
           'ABDDDDDDDDDDDDDCC',
           'aBBBrsBBDDCrsCCbc',
           'gabBrsBBDDCrsCbcd',
           'bbcCrsCCCCCrsCcdd',
           '.DQQrsQPQQQrsQQD.',
           '.DRRrtRQRRRrtRTD.',
           '.CCCrsCCCCCrsCDD.',
           '...122.....rt....',
           '.2244422..1221...',
           '.2422242.2244422.',
           '..23.33..2422242.',
           '..........23.33..')
BONE_, WAX_ = ('#ddd0b4', '#b3a188', '#7a6a55'), ('#641c1a', '#4c1213', '#390d0f', '#1f0607')
LOOK = {**dict(zip("EDCBA", (OX[0], OX[0], OX[1], OX[2], OX[3]))), **dict(zip('gabcd', (B6, B5, B4, B3, B2))), **dict(zip('PQRT', PAGE[:1:-1])), 'h': S7, 'm': S6, 'j': S3, 'r': PAGE[4], 's': PAGE[3], 't': PAGE[2],
        **dict(zip('WVU', BONE_)), **dict(zip('1234', WAX_))}
SEEN = dict(s=(LEFT, 7), se=(SQUARE, 8), e=(RIGHT, 9), ne=(SPINE, 3.5))


@draws(Person, 'book')
def book(self):
    L = 'book'
    self.hook, self.way = round_hips(self, AT, BELT_Z, .35)
    if lying(self):                                                                 # it has slid off to the ground beside them
        c, _ = round_hips(self, 90, BELT_Z - 10.2, 3.4)
        c[2] = 1.0
        self.mid = c
        Own(self, L, c, TOWARD_).part('bo_board', lambda u, v, w: slab(u, v, w, 2.5, 3.4, .2, .1), 'bo_cover', r=4.3)      # as much of the picture as it takes
        self.parts.append(Part(L, f'bo_loop#{len(self.parts)}', sdf.sphere(tuple(self.hook), .8), 'strap', None, 0.0, (tuple(self.hook), .9), None))
        return self
    self.mid = hung(self, self.hook, self.way, BELT_Z - 7.6, .9)
    self.parts.append(Part(L, f'bo_loop#{len(self.parts)}', sdf.sphere(tuple(self.hook), 1.0), 'strap', None, 0.0, (tuple(self.hook), 1.1), None))
    o = Own(self, L, self.mid, self.way, np.array(self.b.seg['hips'].m)[:, 2])
    o.part('bo_board', lambda u, v, w: slab(u, v, w, 2.4, 3.6, .9, .1), 'bo_cover', r=4.5)
    o.part('bo_seals', lambda u, v, w: slab(u, v + 5.0, w, 2.5, 1.7, .3, .1), 'bo_cover', (0, -5.0, 0), 3.2)      # how low the picture has to reach
    return self


@ends('book')
def _(E):
    T, s = Lay(E), E.s
    T.near[np.char.startswith(T.names.astype(str), 'bo_')] = -1e9
    if E.name == 'lying':
        a, h = T.at(s.mid), T.at(s.hook)
        x0, y0 = T.stamp(a, DOWN_IT, LOOK, s.mid, slack=1.4)
        strung(T, h, (x0 + 8, y0 - 1), s.hook, s.mid)
        T.stamp(h, ('.b.', 'gac', '.c.'), LOOK, s.hook, slack=2)
        T.inked()
        return
    if E.facing in SEEN:
        rows, across = SEEN[E.facing]
        P, h = s.mid, T.at(s.hook)
        a = T.at(P)
        top = (a[0], h[1] + 8.5)
        T.stamp(top, rows, LOOK, P, slack=3.0, n=ball_out(len(rows[0]) / 2, 14, 12, 18), middle=(across, 0))
        links(T, (h[0], h[1] + 4), (a[0] - across + rows[0].index('h') + .5, top[1] - .5), s.hook, P, dict(h=S7, m=S6, d=S4), slack=.6 if E.facing == 'ne' else 2.0)
    w = loop_width(s.way)
    if w:
        T.stamp(T.at(s.hook) + (0, 1), LOOP[w], HIDE, s.hook, slack=1.5, cut=True)
    T.inked(2.2)
