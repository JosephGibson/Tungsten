"""The guns, drawn to their bearer: a long gun is half as long as a person is tall
and no thicker than a forearm. Each in its own terms, the fist about (0, 0, 0):
`a` to the muzzle, `b` up, `c` across. A long gun's other hand is at a = 5.6, a
hip gun's at 4.8.
"""
import exact
from shapes import *
from weaponmarks import *


def guard(w, a1, low=-.80, mat='iron', c=.20):
    """A trigger and what goes round it."""
    w.box('w_guard', (-.05, a1), (low, low + .28), c, mat)
    w.box('w_guard', (a1 - .30, a1), (low, .25), c, mat)
    w.bar('w_trigger', (.55, .15, 0), (.8, low + .42, 0), .16, 'brass')


def grip(w, mat='strap', c=.48, low=-1.8, cap='brass'):
    w.plate('w_grip', [(-1.15, .5), (.2, .45), (-.35, low), (-1.55, low + .2)], c, mat, .16)
    if cap:
        w.plate('w_cap', [(-1.7, low + .26), (-.28, low + .04), (-.34, low - .42), (-1.8, low - .2)], c + .09, cap)


# ------------------------------------------------------------- in one hand
def slugger(w):
    """A heavy pistol that throws a slug the size of a thumb: a square slide, a
    great muzzle block with an eagle on its cheek, a horn of a magazine."""
    w.plate('w_frame', [(-1.2, 0), (-1.5, .95), (3.3, .95), (3.3, .3), (2.7, 0)], .56, 'dark', .16)
    w.plate('w_slide', [(-1.7, .85), (-1.95, 1.55), (-1.5, 2.5), (3.4, 2.5), (3.4, .85)], .74, 'steel', .26)
    w.plate('w_block', [(3.1, .25), (3.1, 2.8), (5.1, 2.8), (5.6, 2.3), (5.6, .75), (5.1, .25)], .98, 'iron', .28)
    w.box('w_bore', (5.5, 5.75), (1.05, 2.05), .46, 'ink')
    guard(w, 1.9, -1.0)
    grip(w, c=.52, low=-1.95)
    w.plate('w_mag', [(2.0, .35), (3.2, .35), (3.5, -.8), (4.1, -2.0), (3.1, -2.6), (2.3, -1.2)], .50, 'dark', .14)
    w.plate('w_cap', [(2.9, -2.35), (4.1, -1.7), (4.4, -2.2), (3.1, -2.95)], .60, 'brass')
    w.box('w_port', (.2, 1.8), (1.5, 2.12), .80, 'brass')
    w.box('w_rail', (-.9, 3.0), (2.5, 2.78), .30, 'dark')
    w.box('w_sight', (-1.6, -.95), (2.5, 3.2), .34, 'dark')
    w.box('w_sight', (4.5, 4.95), (2.8, 3.35), .20, 'dark')
    w.box('w_red', (1.6, 2.6), (2.7, 3.05), .33, 'redlit')
    w.emblem('eagle', (4.35, 1.52, 0), (1, 0, 0), (0, 1, 0), 1.12, 1.10, 'gilt')


def revolver(w):
    """A phosphor revolver: a drum of six glass chambers with the green burning
    in them, a tube of it under a vented barrel, a gauge at the back of the
    frame, a tell-tale down the butt."""
    w.plate('w_barrel', [(1.3, 1.22), (1.3, 2.42), (5.7, 2.42), (5.7, 1.22)], .48, 'iron', .12)
    w.bar('w_phos', (1.2, .74, 0), (5.7, .74, 0), .40, 'greenlit')
    w.box('w_clamp', (3.15, 3.65), (.22, 1.3), .54, 'steel')
    w.plate('w_muzzle', [(5.5, .30), (5.5, 2.75), (6.2, 2.75), (6.7, 2.3), (6.7, .75), (6.2, .30)], .62, 'steel', .14)
    w.box('w_bore', (6.6, 6.85), (1.45, 2.1), .26, 'ink')
    w.box('w_front', (5.75, 6.15), (2.7, 3.2), .16, 'steel')
    w.bar('w_drum', (-.75, 1.30, 0), (1.25, 1.30, 0), 1.12, 'steel', cut_=1.12)
    w.bar('w_heat', (-.45, 1.30, 0), (.95, 1.30, 0), 1.17, 'greenlit', cut_=1.12)
    w.box('w_strap', (-1.1, 1.5), (2.36, 2.72), .32, 'iron')
    w.box('w_frame', (-1.1, 1.6), (.02, .36), .44, 'iron')
    w.plate('w_back', [(-1.85, .1), (-2.05, 1.7), (-1.5, 2.72), (-.65, 2.72), (-.65, .1)], .54, 'iron', .16)
    w.disc('w_eye', (-1.28, 1.5), .40, .70, 'greenlit', .5)
    w.plate('w_hammer', [(-1.6, 2.2), (-2.35, 2.75), (-2.2, 3.15), (-1.6, 2.98), (-1.1, 2.55)], .20, 'steel')
    guard(w, 1.4, -.84, 'steel')
    w.plate('w_butt', [(-1.75, .5), (-.35, .45), (-.55, -.5), (-1.15, -1.65), (-2.45, -1.85), (-2.25, -.75)], .52, 'dark', .10)
    w.box('w_line', (-1.72, -1.32), (-1.2, .1), .60, 'greenlit')
    w.plate('w_cap', [(-2.55, -1.45), (-1.1, -1.35), (-1.1, -1.95), (-2.7, -2.15)], .58, 'steel')


def beampistol(w):
    """A beam pistol, a levy's sidearm: a pressed-steel body with a drab cheek,
    the cell before its guard, a flared lens."""
    w.plate('w_body', [(-1.7, .3), (-1.95, 1.2), (-1.5, 2.05), (3.0, 2.05), (3.5, 1.65), (3.5, .6), (2.8, .3)], .62, 'iron', .2)
    w.plate('w_cheek', [(-1.0, .85), (-1.0, 1.6), (1.9, 1.6), (2.2, 1.25), (1.9, .85)], .72, 'drab', .06)
    guard(w, 1.7, -.86)
    grip(w, 'rubber', .48, -1.9, 'iron')
    w.box('w_cell', (1.7, 2.95), (-1.35, .4), .48, 'dark')
    w.box('w_red', (2.0, 2.65), (-.55, -.05), .55, 'redlit')
    w.bar('w_barrel', (3.4, 1.3, 0), (5.1, 1.3, 0), .36, 'iron')
    w.plate('w_flare', [(4.7, .85), (4.7, 1.75), (5.9, 2.05), (5.9, .55)], .56, 'dark', .1)
    w.box('w_redlens', (5.8, 6.1), (.92, 1.68), .34, 'redlit')
    w.box('w_sight', (-1.5, -.9), (2.05, 2.6), .26, 'dark')
    w.box('w_sight', (2.4, 2.8), (2.05, 2.5), .18, 'dark')


# ------------------------------------------------------------ in both hands
def longgun(w):
    """A long gun: a slim laced stock with rounds in its cuff, a worked action
    with its bolt out, a scope on two rings, a prayer slip, a blade."""
    w.plate('w_stock', [(-6.1, 1.0), (-6.1, -1.5), (-5.4, -1.5), (-2.4, -.35), (-1.1, .0), (-1.1, 1.15), (-2.2, .85), (-3.0, 1.25)], .54, 'wood', .2)
    w.plate('w_butt', [(-6.6, 1.15), (-6.6, -1.68), (-6.0, -1.68), (-6.0, 1.15)], .60, 'iron', .1)
    w.box('w_cuff', (-5.3, -3.2), (-1.05, 1.3), .62, 'strap')
    for k in range(3):
        w.box('w_round', (-5.15 + .66 * k, -4.75 + .66 * k), (-.45, .7), .76, 'brass')
    w.plate('w_action', [(-1.5, .2), (-1.5, 1.5), (-1.0, 1.78), (3.5, 1.78), (3.5, .4), (2.8, .15)], .66, 'iron', .18)
    w.box('w_port', (.9, 2.8), (1.0, 1.5), .72, 'ink')
    w.box('w_boltbar', (.4, 2.2), (1.12, 1.46), .78, 'steel')
    w.tube('w_bolt', [(-.4, 1.1, .6), (-.7, .6, 1.25)], .20, 'steel')
    w.box('w_knob', (-1.05, -.42), (.22, .86), .32, 'steel', at=1.35)
    grip(w, 'wood', .46, -1.6, None)
    guard(w, 1.6, -.78)
    w.plate('w_mag', [(1.75, .35), (3.2, .35), (3.6, -1.35), (2.3, -1.75)], .48, 'dark', .12)
    w.plate('w_cap', [(2.15, -1.6), (3.7, -1.15), (3.7, -1.6), (2.2, -2.05)], .56, 'iron')
    w.plate('w_fore', [(3.4, .1), (3.4, 1.25), (8.2, 1.15), (8.2, .45), (7.4, .15)], .54, 'wood', .18)
    w.box('w_upper', (3.6, 7.6), (1.55, 1.88), .34, 'wood')
    w.bar('w_barrel', (3.4, 1.42, 0), (13.2, 1.42, 0), .36, 'iron')
    for a in (4.4, 7.8):
        w.box('w_band', (a - .24, a + .24), (.0, 2.0), .63, 'brass')
    w.box('w_slip', (6.6, 7.35), (-1.5, .3), .64, 'paper')
    w.disc('w_wax', (6.95, .28), .36, .76, 'wax', .55)
    w.bar('w_brake', (12.2, 1.42, 0), (13.7, 1.42, 0), .56, 'dark')
    w.plate('w_front', [(11.2, 1.7), (11.95, 1.7), (11.75, 2.5), (11.45, 2.5)], .17, 'iron')
    w.box('w_lug', (10.6, 11.3), (.5, 1.3), .26, 'iron')
    w.bar('w_hilt', (10.3, .55, 0), (12.2, .55, 0), .30, 'strap')
    w.plate('w_edge', [(12.1, .12), (12.1, .95), (15.8, .88), (17.0, .45), (15.6, .15)], .20, 'steel', .08)
    w.bar('w_scope', (-1.0, 2.72, 0), (2.9, 2.72, 0), .42, 'dark')
    w.bar('w_scope', (2.2, 2.72, 0), (3.5, 2.72, 0), .62, 'dark')
    w.bar('w_scope', (-1.7, 2.72, 0), (-.8, 2.72, 0), .56, 'dark')
    w.box('w_glass', (3.42, 3.66), (2.34, 3.1), .40, 'glass')
    w.box('w_turret', (.5, 1.1), (3.05, 3.5), .24, 'brass')
    for a in (-.3, 1.7):
        w.box('w_mount', (a - .24, a + .24), (1.75, 3.15), .48, 'iron')


def beamgun(w):
    """A beam rifle, what a levy is handed: a pressed box of a body in drab, a
    handle for a sight, the cell with its two lamps, a slotted fore-end and a
    flared lens where a bore would be."""
    w.plate('w_stock', [(-6.1, 1.3), (-6.1, -1.5), (-5.3, -1.5), (-4.6, -.55), (-1.8, -.05), (-1.8, 1.5), (-5.4, 1.5)], .52, 'drab', .16)
    w.plate('w_butt', [(-6.6, 1.45), (-6.6, -1.7), (-6.0, -1.7), (-6.0, 1.45)], .58, 'rubber', .1)
    w.plate('w_body', [(-2.0, .0), (-2.0, 1.7), (-1.5, 2.05), (4.2, 2.05), (4.2, .2), (3.5, -.05)], .66, 'iron', .2)
    w.plate('w_cheek', [(-1.4, .55), (-1.4, 1.5), (1.2, 1.5), (1.5, 1.2), (1.5, .55)], .75, 'drab', .06)
    w.box('w_port', (2.1, 3.8), (1.05, 1.5), .73, 'ink')
    w.box('w_post', (-1.0, -.5), (2.0, 2.85), .24, 'dark')
    w.box('w_post', (2.3, 2.8), (2.0, 2.85), .24, 'dark')
    w.box('w_carry', (-1.2, 3.0), (2.7, 3.08), .28, 'dark')
    grip(w, 'rubber', .46, -1.8, 'iron')
    guard(w, 1.5, -.80)
    w.plate('w_cell', [(1.6, .25), (3.1, .25), (3.4, -1.95), (1.85, -2.1)], .54, 'dark', .1)
    for b in (-.55, -1.25):
        w.box('w_red', (2.1, 2.8), (b - .18, b + .18), .62, 'redlit')
    w.plate('w_fore', [(4.0, .1), (4.0, 1.75), (8.3, 1.75), (8.3, .6), (7.6, .1)], .60, 'drab', .18)
    w.box('w_band', (3.95, 4.4), (.0, 1.9), .68, 'iron')
    w.box('w_band', (8.1, 8.6), (.35, 1.85), .66, 'iron')
    w.bar('w_barrel', (8.4, 1.2, 0), (11.3, 1.2, 0), .38, 'iron')
    w.bar('w_ring', (9.6, 1.2, 0), (10.0, 1.2, 0), .56, 'dark')
    w.plate('w_flare', [(10.8, .72), (10.8, 1.68), (12.4, 2.0), (12.4, .4)], .62, 'dark', .1)
    w.box('w_redlens', (12.3, 12.6), (.80, 1.60), .36, 'redlit')
    w.plate('w_front', [(8.9, 1.5), (9.5, 1.5), (9.35, 2.6), (9.1, 2.6)], .17, 'iron')


def plasma(w):
    """A plasma rifle: the fire kept between coils in a caged throat, a flask of
    what it burns under the action, vents along the top for what it cannot hold."""
    w.plate('w_stock', [(-5.8, 1.2), (-5.8, -1.45), (-5.0, -1.45), (-2.0, -.25), (-2.0, 1.35)], .54, 'dark', .16)
    w.plate('w_butt', [(-6.3, 1.35), (-6.3, -1.65), (-5.7, -1.65), (-5.7, 1.35)], .60, 'rubber', .1)
    w.plate('w_body', [(-2.2, -.1), (-2.2, 1.8), (-1.6, 2.3), (2.2, 2.3), (2.8, 1.8), (2.8, -.1)], .84, 'iron', .26)
    w.disc('w_dial', (-1.1, 1.15), .62, .92, 'brass', .7)
    w.disc('w_blue', (-1.1, 1.15), .38, .99, 'plasma', .7)
    grip(w, 'strap', .48, -1.8, 'brass')
    guard(w, 1.4, -.82)
    w.bar('w_flask', (2.2, .1, 0), (2.4, -1.9, 0), .62, 'steel')
    w.bar('w_cap', (2.38, -1.75, 0), (2.44, -2.3, 0), .48, 'brass')
    w.box('w_blue', (2.1, 2.5), (-1.4, -.5), .68, 'plasma')
    w.bar('w_core', (2.6, 1.1, 0), (7.9, 1.1, 0), .74, 'plasma')
    for k in range(6):
        w.bar('w_coil', (2.95 + .88 * k, 1.1, 0), (3.33 + .88 * k, 1.1, 0), 1.06, 'brass' if k in (0, 5) else 'dark')
    w.plate('w_hood', [(2.4, 1.95), (2.4, 2.9), (6.9, 2.9), (7.9, 2.3), (7.9, 1.95)], .66, 'iron', .2)
    w.box('w_fore', (3.0, 7.4), (-.55, .2), .50, 'dark')
    w.bar('w_yoke', (7.8, 1.1, 0), (8.7, 1.1, 0), 1.16, 'iron')
    w.bar('w_barrel', (8.6, 1.1, 0), (11.0, 1.1, 0), .54, 'iron')
    for s in SIDES:
        w.bar('w_fin', (8.6, 1.1 + .75 * s, 0), (10.8, 1.1 + .62 * s, 0), .22, 'steel')
    w.bar('w_ring', (10.4, 1.1, 0), (11.4, 1.1, 0), .84, 'dark')
    w.box('w_blue', (11.35, 11.6), (.70, 1.50), .40, 'plasma')
    w.tube('w_cable', [(-1.9, .4, .8), (-.4, -.35, 1.0), (1.6, -.4, .9)], .20, 'rubber')
    w.plate('w_sight', [(-1.7, 2.2), (-1.7, 3.0), (-1.2, 3.0), (-.9, 2.2)], .30, 'dark')
    w.plate('w_front', [(8.0, 2.1), (8.2, 2.8), (8.5, 2.8), (8.7, 2.1)], .17, 'brass')


def arc(w, beat=0):
    """An arc gun: three glass valves on a slim action, a wound bore with the
    light running through it, two white insulators and the prongs, the arc
    loose between them."""
    w.bar('w_stock', (-5.4, .95, 0), (-1.7, 1.05, 0), .36, 'dark')
    w.bar('w_stock', (-5.2, -.85, 0), (-1.8, .30, 0), .28, 'dark')
    w.plate('w_butt', [(-6.1, 1.45), (-6.1, -1.4), (-5.4, -1.4), (-5.1, .0), (-5.4, 1.45)], .56, 'iron', .14)
    w.plate('w_action', [(-2.0, .1), (-2.0, 1.55), (-1.4, 1.98), (2.3, 1.98), (2.9, 1.5), (2.9, .35), (2.2, .0)], .80, 'iron', .24)
    w.disc('w_dial', (-1.05, 1.02), .60, .89, 'brass', .7)
    w.disc('w_lit', (-1.05, 1.02), .36, .96, 'arclit', .7)
    for k in range(3):
        w.box('w_lit', (.15 + .80 * k, .50 + .80 * k), (.5, 1.5), .87, 'arclit')
    grip(w, 'rubber', .48, -1.7, None)
    guard(w, 1.4, -.78)
    for a in (-1.35, .1, 1.55):
        w.bar('w_socket', (a, 1.9, 0), (a, 2.26, 0), .60, 'brass')
        w.bar('w_jar', (a, 2.2, 0), (a, 3.5, 0), .46, 'arclit')
        w.bar('w_crown', (a, 3.4, 0), (a, 3.85, 0), .56, 'brass')
    w.box('w_bus', (-1.6, 1.8), (3.78, 4.06), .20, 'dark')
    w.tube('w_cable', [(1.7, 3.9, 0), (3.0, 3.8, 0), (4.4, 3.1, 0), (6.2, 2.3, 0)], .20, 'rubber')
    w.bar('w_core', (2.6, 1.05, 0), (7.4, 1.05, 0), .56, 'arclit')
    for k in range(5):
        w.bar('w_coil', (2.95 + .96 * k, 1.05, 0), (3.42 + .96 * k, 1.05, 0), .84, 'brass' if k in (0, 4) else 'iron')
    w.box('w_fore', (3.0, 6.6), (-.40, .32), .42, 'dark')
    w.bar('w_yoke', (7.3, 1.05, 0), (8.1, 1.05, 0), 1.16, 'iron')
    for s in SIDES:
        w.bar('w_white', (8.0, 1.05 + .88 * s, 0), (9.0, 1.05 + 1.06 * s, 0), .40, 'white')
        w.bar('w_tine', (8.9, 1.05 + 1.06 * s, 0), (10.4, 1.05 + 1.52 * s, 0), .26, 'steel')
        w.bar('w_tine', (10.4, 1.05 + 1.52 * s, 0), (12.5, 1.05 + .80 * s, 0), .26, 'steel', .16)
    w.bar('w_needle', (8.0, 1.05, 0), (9.8, 1.05, 0), .28, 'brass', .16)
    if beat is None:
        return
    sparks(w, (9.6, 1.05, 0), (12.3, 1.8, 0), beat, 1, 4, .4)
    sparks(w, (9.6, 1.05, 0), (12.3, .3, 0), beat, 2, 4, .4)
    sparks(w, (10.5, 2.5, 0), (10.5, -.4, 0), beat, 3, 4, .55)
    sparks(w, (12.4, 1.9, 0), (14.4, 1.05 + exact.chance(beat)(-1.5, 1.5), 0), beat, 4, 3, .5, .15)


def gun(w, back=0.0):
    """The Wardens' street gun, an executioner's pump-action: a wide bore under
    a holed shield, the tube below it as long, a ribbed pump, a skull on its
    cheek, four shells on its stock and a tally of those it was fired at. `back`:
    how far the pump is drawn."""
    w.plate('w_stock', [(-6.1, 1.35), (-6.1, -1.85), (-5.4, -1.85), (-2.5, -.7), (-1.7, -.25), (-1.7, 1.25), (-2.7, 1.2), (-3.3, 1.55)], .60, 'dark', .2)
    w.plate('w_butt', [(-6.7, 1.5), (-6.7, -2.05), (-6.0, -2.05), (-6.0, 1.5)], .68, 'rubber', .1)
    w.box('w_cuff', (-5.6, -2.8), (-.6, .6), .68, 'strap')
    for k in range(4):
        w.box('w_shell', (-5.45 + .68 * k, -5.0 + .68 * k), (-.35, 1.0), .86, 'law')
        w.box('w_brass', (-5.47 + .68 * k, -4.98 + .68 * k), (-.85, -.35), .90, 'brass')
    w.plate('w_action', [(-2.0, .0), (-2.0, 1.8), (-1.4, 2.3), (3.0, 2.3), (3.4, 2.0), (3.4, .0), (2.7, -.25), (-1.4, -.25)], .86, 'iron', .25)
    w.box('w_port', (1.4, 3.1), (1.2, 1.95), .92, 'ink')
    if back:
        w.box('w_shell', (1.5, 2.3), (1.35, 1.85), 1.3, 'law')
        w.box('w_brass', (2.3, 2.7), (1.35, 1.85), 1.32, 'brass')
    w.emblem('skull', (-.25, 1.12, 0), (1, 0, 0), (0, 1, 0), .92, 1.05, 'bone')
    grip(w, 'strap', .52, -2.0, 'brass')
    guard(w, 1.7, -1.0, 'dark')
    w.bar('w_barrel', (3.2, 1.7, 0), (12.0, 1.7, 0), .62, 'steel')
    w.plate('w_shroud', [(3.2, 1.65), (3.2, 2.5), (3.5, 2.78), (8.1, 2.78), (8.5, 2.4), (8.5, 1.65)], .80, 'dark', .2)
    w.bar('w_tube', (3.2, .32, 0), (10.8, .32, 0), .46, 'iron')
    w.bar('w_cap', (10.6, .32, 0), (11.3, .32, 0), .58, 'brass')
    w.plate('w_clamp', [(9.5, -.3), (9.5, 2.45), (10.2, 2.45), (10.2, -.3)], .78, 'dark', .16)
    o = -back
    w.plate('w_pump', [(4.0 + o, -.60), (4.3 + o, -.92), (7.3 + o, -.92), (7.7 + o, -.60), (7.7 + o, 1.0), (4.0 + o, 1.0)], .84, 'wood', .22)
    w.box('w_law', (10.8, 11.4), (.95, 2.5), .72, 'law')
    w.plate('w_brake', [(11.4, .65), (11.4, 2.85), (12.7, 2.85), (13.5, 2.55), (12.8, 2.2), (13.5, 1.8), (12.8, 1.45), (13.5, 1.05), (12.8, .75), (13.2, .65)], .92, 'iron', .16)
    w.plate('w_sight', [(-1.4, 2.25), (-1.4, 3.0), (-.9, 3.0), (-.7, 2.25)], .32, 'dark')
    w.plate('w_front', [(11.7, 2.8), (11.85, 3.4), (12.2, 3.4), (12.6, 2.8)], .17, 'brass')


# -------------------------------------------------------- two more blades
def duel(w):
    """A duelling sword: a needle of a blade, a cup of pierced brass over the
    hand, a bow for the knuckles."""
    w.bar('w_wire', (-1.9, 0, 0), (1.0, 0, 0), .42, 'black')
    w.bar('w_foot', (-3.0, 0, 0), (-1.85, 0, 0), .66, 'brass')

    def cup(q):
        x, r = q[..., 0], exact.hypot(q[..., 1], q[..., 2])
        d = exact.hypot((x - .3) / 1.0, r / 1.0) - 1.95
        return np.maximum(np.maximum(np.abs(d) - .22, .95 - x), r - 1.9) * .9
    w.add('w_cup', cup, 'brass', (1.5, 0, 0), 2.3)
    w.bar('w_quillon', (1.15, -2.7, 0), (1.15, 2.7, 0), .22, 'steel')
    w.tube('w_bow', [(1.2, -1.75, 0), (.3, -2.05, 0), (-1.5, -1.75, 0), (-2.5, -.4, 0)], .22, 'brass')
    w.plate('w_ricasso', [(1.9, -.55), (1.9, .55), (4.2, .5), (4.2, -.5)], .30, 'steel')
    w.plate('w_blade', [(3.8, .46), (15.5, .30), (19.6, 0), (15.5, -.30), (3.8, -.46)], .20, 'steel', .1)


def knife(w):
    """A combat knife: a clipped point, a saw along its back, a ribbed grip."""
    w.bar('w_grip', (-2.0, 0, 0), (.9, 0, 0), .44, 'rubber', ratio=.8)
    w.bar('w_foot', (-2.7, 0, 0), (-1.9, 0, 0), .56, 'iron')
    w.plate('w_guard', [(.8, -1.05), (.8, 1.05), (1.3, 1.25), (1.3, -1.05)], .42, 'iron')
    saw = [(1.8 + .30 * k, -.72 if k % 2 == 0 else -.40) for k in range(10)]
    w.plate('w_blade', [(1.2, .74), (5.6, .74), (7.9, -.18), (6.7, -.58), (4.9, -.72)] + saw[::-1] + [(1.2, -.72)], .20, 'steel', .08)


# ----------------------------------------------- what a priest leans on, and a stoker
def shovel(w):
    """A stoker's shovel, stood on its blade: head down, its handle at the hand."""
    w.bar('w_haft', (-24.8, 0, 0), (-3.4, 0, 0), .48, 'wood')
    w.bar('w_haft', (-3.1, -1.8, 0), (-3.1, 1.8, 0), .48, 'wood')
    w.bar('w_socket', (-21.8, 0, 0), (-25.6, 0, 0), .6, 'dark', .92)

    def blade(q):
        a, b, c = q[..., 0] + 31.8, q[..., 1], q[..., 2]
        half = exact.interp(a, [.2, 1.0, 5.6, 7.0], [2.0, 2.5, 2.7, 1.4])
        bow = c + .3 - .055 * b * b
        return np.maximum(np.maximum(np.abs(bow) - .3, np.abs(b) - half), np.maximum(.2 - a, a - 7.0)) * .85
    w.add('w_pan', blade, 'iron', (-28.2, 0, 0), 5.0)


# ------------------------------------------------------------ what is painted on them
def worn_(m, r, over):
    """Drab paint gone at the knocks, to the metal."""
    over[m & (fbm(r, .8, 31) > .70)] = 'iron'


@marked
def on_slugger(on, face, top, x, y, z, r, shift, over):
    holster(on, x, y, r, shift, over)
    m = on('w_slide')
    over[m & face & (x < .1) & (x > -1.7) & (np.mod(x - .3 * y, .66) < .27)] = 'ink'
    over[m & face & (x > 2.1) & (x < 3.1) & (np.mod(x - .3 * y, .62) < .26)] = 'ink'
    shift[m & face & (np.abs(y - 1.12) < .16)] -= 1.5
    m = on('w_mag')
    q = 2.62 + .13 * y * y
    over[m & face & (np.abs(x - q) < .30) & (np.mod(y + .1, .72) < .42) & (y > -2.2)] = 'brass'
    over[on('w_frame') & dot(x, y, ((-.8, .5), (2.7, .6)), .20)] = 'steel'
    m = on('w_block')
    shift[m & (x > 5.1)] += .8
    shift[m & face & (np.abs(x - 3.35) < .15)] -= 1.4


@marked
def on_revolver(on, face, top, x, y, z, r, shift, over):
    holster(on, x, y, r, shift, over)
    m = on('w_heat')                                                       # six chambers: glass between the drum's ribs, a hot heart in each
    th = np.mod(exact.angle(y - 1.30, z) * 3 / np.pi + .5, 1.0)
    over[m & (th > .62)] = 'dark'
    shift[m & (th < .62)] += (1.6 * (np.abs(th - .31) < .15) - .4)[m & (th < .62)]
    m = on('w_phos')
    shift[m] += (1.2 * (y > .74))[m]
    m = on('w_barrel')
    over[m & face & (np.abs(y - 1.92) < .17) & dash(x, 1.85, 5.3, 1.155, .58)] = 'greenlit'                    # vents, and what burns behind them
    m = on('w_butt')
    shift[m & face & (np.mod(x - y, .87) < .29)] -= 1.6


@marked
def on_longgun(on, face, top, x, y, z, r, shift, over):
    m = on('w_stock', 'w_fore', 'w_upper', 'w_grip')
    shift[m] += (grain(r, k=.6)[m] - .5) * 2.4
    over[on('w_fore') & face & dash(x, 4.9, 7.3, .70, .27) & (np.abs(y - .72) < .27)] = 'ink'
    m = on('w_action')
    over[m & face & dot(x, y, ((-1.05, .55), (3.05, .7)), .20)] = 'steel'
    over[m & face & (np.abs(y - .62) < .20) & dash(x, -.5, 1.5, .62, .27)] = 'white'
    m = on('w_mag')
    shift[m & face & (np.abs(np.mod(y + .3 * x, .9) - .45) < .16)] -= 1.8
    over[on('w_brake') & (np.mod(x, .66) < .27)] = 'ink'
    m = on('w_edge')
    shift[m & (y < .40)] += 1.8
    shift[on('w_scope') & (np.abs(y - 2.86) < .15)] += 1.8
    shift[on('w_round') & (y < -.10)] -= 1.6
    m = on('w_barrel')
    shift[m & (y > 1.45)] += 1.0


@marked
def on_beamgun(on, face, top, x, y, z, r, shift, over):
    m = on('w_stock')
    shift[m & face & (np.abs(y - .55) < .15) & (x < -2.4)] -= 1.7                     # a pressed groove
    m = on('w_cheek')
    over[m & face & (np.abs(y - 1.05) < .24) & dash(x, -1.1, .9, .64, .27)] = 'white'
    worn_(m, r, over)
    worn_(on('w_fore', 'w_stock'), r, over)
    m = on('w_fore')
    over[m & face & dash(x, 4.8, 7.9, .74, .34) & (np.abs(y - 1.18) < .34)] = 'ink'
    shift[m & face & (np.abs(y - .55) < .15)] -= 1.4
    m = on('w_body')
    over[m & face & dot(x, y, ((-1.6, .3), (3.7, .5)), .20)] = 'steel'
    m = on('w_flare')
    over[m & face & dash(x, 11.1, 12.3, .60, .26) & (np.abs(y - 1.2) < .42)] = 'ink'
    shift[m & (x > 12.1)] += 1.6
    m = on('w_cell')
    shift[m & face & (np.abs(y + 1.75) < .14)] -= 1.6
    shift[on('w_red') & (np.abs(x - 2.45) < .2)] += .9
    shift[on('w_redlens') & (np.abs(y - 1.2) < .2)] += 1.0
    shift[on('w_barrel') & (y > 1.24)] += 1.0


@marked
def on_beampistol(on, face, top, x, y, z, r, shift, over):
    holster(on, x, y, r, shift, over)
    m = on('w_cheek')
    over[m & face & (np.abs(y - 1.22) < .2) & dash(x, -.6, 1.2, .62, .27)] = 'white'
    worn_(m, r, over)
    m = on('w_body')
    over[m & face & (x < -1.0) & (np.mod(x, .60) < .26) & (y > .7) & (y < 1.8)] = 'ink'
    m = on('w_flare')
    over[m & face & dash(x, 4.95, 5.7, .56, .25) & (np.abs(y - 1.3) < .36)] = 'ink'
    shift[m & (x > 5.6)] += 1.6
    shift[on('w_redlens') & (np.abs(y - 1.3) < .2)] += 1.0


@marked
def on_plasma(on, face, top, x, y, z, r, shift, over):
    m = on('w_core')
    shift[m] += (1.3 * (np.abs(y - 1.1) < .22))[m] + ((fbm(r, 1.0, 11) - .5) * 1.4)[m]
    m = on('w_coil')
    shift[m & (y > 1.6)] += 1.0
    shift[m & (y < .6)] -= .9
    m = on('w_hood')
    over[m & face & dash(x, 2.9, 7.2, .78, .34) & (np.abs(y - 2.42) < .27)] = 'ink'
    over[m & top & dash(x, 2.9, 7.2, .78, .34) & (np.abs(z) < .4)] = 'plasma'
    m = on('w_body')
    over[m & face & dot(x, y, ((-1.8, .3), (2.3, .3), (2.2, 1.75)), .21)] = 'steel'
    over[m & face & (np.mod(x + y, .84) < .36) & (y > .1) & (y < .62) & (x > -.4) & (x < 2.0)] = 'law'
    shift[on('w_flask') & (np.abs(y + .1) < .16)] -= 1.8
    shift[on('w_blue') & (np.abs(y - 1.1) < .2)] += 1.2
    shift[on('w_barrel') & (y > 1.2)] += .9
    over[on('w_ring') & (x > 11.2)] = 'steel'


@marked
def on_arc(on, face, top, x, y, z, r, shift, over):
    m = on('w_action')
    over[m & face & dot(x, y, ((-1.6, .4), (-1.6, 1.62), (2.5, .5), (2.4, 1.6)), .20)] = 'steel'
    m = on('w_jar')
    k = np.mod(x + 1.35 + .72, 1.45) - .72
    shift[m] += (1.7 * (np.abs(k) < .17) - .7 * (np.abs(k) > .32))[m]
    m = on('w_coil')
    shift[m & (y > 1.4)] += 1.2
    shift[m & (y < .5)] -= .9
    m = on('w_white')
    over[m & (np.mod(x + .2 * np.abs(y - 1.05), .50) < .20)] = 'iron'
    over[on('w_fore') & face & dash(x, 3.3, 6.3, .74, .32)] = 'ink'
    m = on('w_core')
    shift[m] += (1.4 * (np.abs(y - 1.05) < .3))[m]
    over[on('w_yoke') & face & (exact.hypot(x - 7.7, y - 1.05) < .27)] = 'arclit'
    over[on('w_butt') & face & (np.mod(x + y, .96) < .44) & (y < .7) & (y > -1.0)] = 'white'


@marked
def on_gun(on, face, top, x, y, z, r, shift, over):
    m = on('w_shroud')
    hole = np.mod(x - 3.6, .94) - .47
    in_ = (x > 3.6) & (x < 8.3)
    over[m & face & in_ & (exact.hypot(hole, y - 2.16) < .28)] = 'ink'
    shift[m & face & in_ & (exact.hypot(hole, y - 2.16) >= .28) & (y < 2.0)] += 1.4
    over[m & top & in_ & (exact.hypot(hole, z) < .30)] = 'ink'
    m = on('w_pump')
    k = np.mod(x, .74)
    over[m & face & (k < .28) & (y < .85) & (y > -.7)] = 'ink'
    shift[m & face & (k > .5)] += 1.0
    m = on('w_action')
    over[m & face & dot(x, y, ((-1.6, .3), (3.0, .3), (-1.45, 1.75), (.9, .2)), .20)] = 'steel'
    over[m & face & (np.abs(y - .66) < .22) & dash(x, 1.2, 3.0, .62, .27)] = 'white'
    m = on('w_stock')                                                     # a tally
    over[m & face & (y > .62) & (y < 1.14) & dash(x, -5.7, -3.6, .56, .22)] = 'white'
    m = on('w_barrel')
    shift[m & (y > 1.75)] += 1.0
    shift[m & (y < 1.35)] -= 1.3
    shift[on('w_shell') & (np.abs(y - .55) < .16) & (x < 0)] -= 1.2
    over[on('w_clamp') & dot(x, y, ((9.85, 1.05),), .22)] = 'steel'
    m = on('w_brake')
    over[m & face & (np.mod(x + .35 * y, .72) < .30) & (y > .95) & (y < 2.5) & (x > 11.6) & (x < 12.7)] = 'ink'
    over[m & (x > 12.8)] = 'steel'


@marked
def on_duel(on, face, top, x, y, z, r, shift, over):
    m = on('w_wire')
    over[m & (np.mod(x + .5 * y, .60) < .25)] = 'gilt'
    m = on('w_blade')
    shift[m & (y > .02)] += 1.6
    shift[m & (y < -.05)] -= .8
    m = on('w_cup')
    a = exact.angle(y, z)
    over[m & (np.mod(a * 5 / np.pi, 1.0) < .30) & (exact.hypot(y, z) > .8) & (exact.hypot(y, z) < 1.55)] = 'ink'       # pierced
    shift[m & (exact.hypot(y, z) > 1.6)] += 1.2


@marked
def on_knife(on, face, top, x, y, z, r, shift, over):
    m = on('w_blade')
    shift[m & (y > .34)] += 1.7                                          # the ground edge
    over[m & face & (np.abs(y - .02) < .17) & (x > 1.9) & (x < 5.0)] = 'iron'
    shift[m & (y < -.36)] -= 1.0
    over[on('w_grip') & (np.mod(x, .64) < .26)] = 'ink'


@marked
def on_shovel(on, face, top, x, y, z, r, shift, over):
    m = on('w_haft')
    shift[m] += (grain(r, k=.6)[m] - .5) * 2.0
    m = on('w_pan')
    shift[m & (x < -30.4)] += 1.8
    shift[m & (np.abs(y) < .2) & (x > -29.0)] -= 1.4
    over[m & rust(r, .66, 35)] = 'rusted'


THINGS.update({f.__name__: f for f in (slugger, revolver, longgun, arc, gun, beamgun, beampistol, plasma, duel, knife, shovel)})
