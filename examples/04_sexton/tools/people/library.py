"""The families of the people's art, a layer each: which pieces are whose, and on
which bodies they are in the game. `build.py` builds one; `tools/families/` has
what the engine knows of each, and `test_people.py` holds the two to each other.
"""
import functools

import store
from bake import *

BUILT = ('man_lean',)                                                       # the bodies that are in the game
GRAFTS = ('iron', 'hook', 'breech', 'grave', 'quick')                        # an arm graft's two halves are a family
BODIES, CHAMPION, ORDERS = 'people_body', 'people_champion', 'people_orders'      # the last has no picture
FAMILIES = (BODIES, 'people_legs', 'people_leg_grafts', 'people_cloth', 'people_habit', 'people_plate', 'people_rolled', 'people_sleeves', 'people_hands', *(f'people_{a}' for a in GRAFTS),
            'people_head', 'people_worn', 'people_held', CHAMPION, ORDERS)


def family_of(home, piece):
    """Which family has a piece of one body, or of all."""
    kind = kind_of(piece)
    if home == 'giant':
        return CHAMPION
    if piece in ('trunk', 'neck'):
        return BODIES
    if piece.startswith('leg_'):
        return 'people_legs' if piece.startswith('leg_boot_') else 'people_leg_grafts'
    if piece in ('habit', 'mantle', 'hood_down', 'habit_hood'):
        return 'people_habit'
    if piece == 'plate' or piece in PADS or piece.startswith('mail_'):
        return 'people_plate'
    if kind == 'body':
        return 'people_cloth'
    if kind == 'limbs':
        what = piece.split('_')[1]
        return f'people_{what}' if what in GRAFTS else {'rolled': 'people_rolled', 'coat': 'people_sleeves'}[what] if piece.startswith('upr_') else 'people_hands'
    if kind == 'held' or piece.startswith('st_'):
        return 'people_held'
    return 'people_worn' if piece in CHEST or piece in BACK or piece in BELT else 'people_head'


@functools.cache
def pieces(family, built=BUILT):
    """[(whose, a piece)] of a family, by the bodies that are in the game: ask `store.current` first."""
    return [(home, piece) for body in dict.fromkeys(('man_lean', *built)) for home, piece in store.pieces_of((body,)) if (home == 'any' or home in built) and family_of(home, piece) == family]
