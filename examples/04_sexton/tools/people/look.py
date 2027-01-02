"""What the people are made of: their ramps and their materials.
"""
from rigging import *
from toolkit import ink
import house

R = house.RAMPS
SOOT, BRASS, BONE, RUST, AMBER = (R[k] for k in ('soot', 'brass', 'bone', 'rust', 'amber'))
LEATHER = ('#120c08', '#23170f', '#382618', '#523824', '#6e4d33', '#8d6748')
LINEN = ('#1f1b17', '#3a342d', '#5b5347', '#7d7363', '#a09480', '#c4b8a0')
CLOTH = ('#26262b', '#45454b', '#68676b', '#8e8b8b', '#b5b0aa', '#dbd5ca')   # undyed: what a dye multiplies
METAL = ('#1b1b1e', '#38373b', '#5e5c60', '#8b8888', '#bab5af', '#e8e2d8')   # the same for a graft: brass, black iron or the Sexton's own
GREY = ('#1c1b1c', '#3a3838', '#5d5955', '#87817a', '#b3aca1')
PALE = ('#2d1b1a', '#573633', '#85594f', '#ae8274', '#cda999', '#e2c9b6')
WAX = ('#220506', '#4d0c0e', '#80181a', '#b03328')
CERAMIC = ('#0a0a0b', '#141416', '#212123', '#323235', '#4a4a4d', '#6d6c6e', '#a09e9c')   # fired black, and glossy
LAW = ('#240806', '#4a100c', '#7e1e14', '#aa3120', '#d05338', '#ee8a66')     # the law's enamel: hotter than the Sexton's oxblood
PHOS = ('#0a110b', '#122015', '#2a4a34', '#3f6e4a', '#5c9463', '#86bb82', '#b4dda6', '#dcf6cf')  # 12b's green glass
REDLIT = ('#3a0604', '#8c140a', '#e8301a', '#ff7a4a', '#ffd0a8')             # the law's own light
CYAN = ('#03222a', '#06485a', '#008db4', '#00d2f2', '#74efff', '#eafdff')  # the arc: electric, purer than the house's cyan, white at its heart
RELIC = ('#060b2a', '#10206e', '#1b3fd0', '#2f6bff', '#63a0ff', '#a9ccff', '#eef5ff')    # a relic's fire
GILT = BRASS + ('#f0e2bd',)                                                # gold: brass with the tallow's top step to shine
DRAB = ('#13140f', '#24261b', '#3a3d2b', '#55593f', '#747858', '#979a78')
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
    'page': M(('#2e2617', '#4a3f2a', '#6d6045', '#94866a', '#b9ac8d', '#d8ccae'), 1.6, 4.7, 0.08, 1.6),
    'drab': M(DRAB, 1.0, 4.6, 0.07, 1.4),
    'rusted': M(RUST, 0.2, 2.8, 0.10, 1.4, gloss=0.3),
    'lead': M(SOOT, 3.0, 6.4, 0.06, 2.0, gloss=0.5),
    'paper': M(BONE, 2.0, 5.0, 0.06, 2.0),
    'bone': M(BONE, 1.6, 4.8, 0.05, 2.0),
    'wax': M(WAX, 1.0, 3.2, 0.0, 1.0, gloss=0.5),
    'tallow': M(R['tallow'], 2.6, 6.0, 0.05, 2.0),
    'wood': M(('#17100a', '#2a1e13', '#43311f', '#5f472e', '#7d6141', '#9b7e58'), 0.8, 4.4, 0.10, 1.6),
    'glass': M(PHOS, 1.0, 4.4, 0.0, 1.0, gloss=1.4),
    'ink': M(SOOT, 0.0, 0.0),
    'verdigris': M(R['verdigris'], 0.6, 2.8, 0.05, 2.0),
    'sack': M(('#241c12', '#40331f', '#64512f', '#8a7346', '#ad9563'), 0.8, 4.0, 0.10, 1.6),
    # what glows: it keeps its steps, and no dye or dark reaches it
    'greenlit': M(PHOS, 2.8, 6.4, gloss=1.0, glow=True),
    'redlit': M(REDLIT, 1.1, 3.2, gloss=1.0, glow=True),
    'arclit': M(CYAN, 2.1, 3.7, gloss=.7, glow=True),
    'bolt': M(CYAN, 4.0, 5.2, glow=True),                                  # loose lightning alone is white
    'relic': M(RELIC, 2.0, 4.5, gloss=.8, glow=True),
    'plasma': M(RELIC, 2.3, 4.3, gloss=.5, glow=True),                         # fire in a bottle: paler than a relic's
    'gilt': M(GILT, 2.0, 5.7, 0.03, 2.0, gloss=1.5),
    'enamel': M(('#2b1405', '#5b2c08', '#94500d', '#c77a17', '#e6a531', '#f6cf6a'), 1.2, 4.6, 0.06, 1.2, gloss=0.7),     # a saw's paint
    'ochre': M(('#2a1c07', '#563a0f', '#8a6118', '#b98a26', '#d9b04a'), 1.0, 3.9, 0.05, 1.4, gloss=0.4),
    'flame': M(AMBER, 2.0, 4.0, gloss=1.0, glow=True),
}
