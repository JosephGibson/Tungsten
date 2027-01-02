"""What the people are made of: their ramps and their materials.
"""
from rigging import *
from toolkit import ink
import house

R, P = house.RAMPS, house.PEOPLE
SOOT, BRASS, BONE, RUST, AMBER = (R[k] for k in ('soot', 'brass', 'bone', 'rust', 'amber'))
LEATHER, LINEN, WAX, DRAB, CERAMIC, LAW = (P[k] for k in ('leather', 'linen', 'wax', 'drab', 'ceramic', 'law'))
CLOTH, METAL, PALE, GREY = (P[k] for k in ('undyed', 'metal', 'pale', 'tin'))      # the first two a dye multiplies: a graft's is brass, black iron or the Sexton's own
GILT, PHOS = P['gilt'], P['green']
REDLIT, CYAN, RELIC = (P[k] for k in ('lawlight', 'arc', 'relic'))            # what glows
OUT = SOOT[0]

M = ink.Material
MATERIALS = {
    'flesh': M(PALE, 1.2, 4.8, 0.03, 2.0),
    'linen': M(LINEN, 1.0, 4.6, 0.07, 1.6),
    'hose': M(SOOT, 1.8, 4.8, 0.06, 1.2),
    'boot': M(LEATHER, 0.6, 3.8, 0.08, 1.4, gloss=0.15),
    'sole': M(SOOT, 0.6, 1.6),
    'cloth': M(CLOTH, 0.9, 4.9, 0.06, 1.3),
    'leather': M(LEATHER, 1.3, 5.0, 0.09, 1.1, gloss=0.12),
    'strap': M(LEATHER, 0.4, 2.8, 0.06, 2.0),
    'black': M(SOOT, 0.7, 3.4, 0.05, 1.2, gloss=0.2),
    'quilt': M(SOOT, 0.6, 2.6, 0.05, 1.2),
    'rubber': M(SOOT, 0.6, 3.2, 0.0, 1.0, gloss=0.5),
    'brass': M(BRASS, 1.4, 4.8, 0.05, 1.5, gloss=0.8),
    'iron': M(SOOT, 1.4, 5.6, 0.08, 1.3, gloss=0.8),
    'dark': M(SOOT, 0.7, 3.6, 0.06, 1.3, gloss=0.5),
    'steel': M(SOOT, 4.0, 7.0, 0.06, 2.0, gloss=1.2),
    'ceramic': M(CERAMIC, 1.5, 4.9, 0.04, 1.0, gloss=1.3),
    'ceramic2': M(CERAMIC, 1.0, 4.0, 0.05, 1.2, gloss=1.0),
    'chip': M(BONE, 2.4, 4.4, 0.06, 2.0),
    'law': M(LAW, 1.2, 4.1, 0.05, 1.2, gloss=0.6),
    'lawcloth': M(LAW, 0.8, 3.4, 0.06, 1.3),
    'white': M(BONE, 2.6, 4.8, 0.08, 1.8),
    'page': M(P['page'][:6], 1.6, 4.7, 0.08, 1.6),
    'drab': M(DRAB, 1.0, 4.6, 0.07, 1.4),
    'rusted': M(RUST, 0.2, 2.8, 0.10, 1.4, gloss=0.3),
    'lead': M(SOOT, 3.0, 6.4, 0.06, 2.0, gloss=0.5),
    'paper': M(BONE, 2.0, 5.0, 0.06, 2.0),
    'bone': M(BONE, 1.6, 4.8, 0.05, 2.0),
    'wax': M(WAX, 1.0, 3.2, 0.0, 1.0, gloss=0.5),
    'tallow': M(R['tallow'], 2.6, 6.0, 0.05, 2.0),
    'wood': M(P['wood'], 0.8, 4.4, 0.10, 1.6),
    'glass': M(PHOS, 1.0, 4.4, 0.0, 1.0, gloss=1.4),
    'ink': M(SOOT, 0.0, 0.0),
    'verdigris': M(R['verdigris'], 0.6, 2.8, 0.05, 2.0),
    'sack': M(P['sack'], 0.8, 4.0, 0.10, 1.6),
    # what glows: it keeps its steps, and no dye or dark reaches it
    'greenlit': M(PHOS, 2.8, 6.4, gloss=1.0, glow=True),
    'redlit': M(REDLIT, 1.1, 3.2, gloss=1.0, glow=True),
    'arclit': M(CYAN, 2.1, 3.7, gloss=.7, glow=True),
    'bolt': M(CYAN, 4.0, 5.2, glow=True),                                  # loose lightning alone is white
    'relic': M(RELIC, 2.0, 4.5, gloss=.8, glow=True),
    'plasma': M(RELIC, 2.3, 4.3, gloss=.5, glow=True),                         # fire in a bottle: paler than a relic's
    'gilt': M(GILT, 2.0, 5.7, 0.03, 2.0, gloss=1.5),
    'enamel': M(P['enamel'], 1.2, 4.6, 0.06, 1.2, gloss=0.7),     # a saw's paint
    'ochre': M(('#2a1c07', '#563a0f', '#8a6118', '#b98a26', '#d9b04a'), 1.0, 3.9, 0.05, 1.4, gloss=0.4),
    'flame': M(AMBER, 2.0, 4.0, gloss=1.0, glow=True),
}
