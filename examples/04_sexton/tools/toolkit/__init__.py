"""The game's generation toolkit: the primitives its asset scripts draw and
synthesize from, on Python's standard library alone (3.10 and later) but
for `sdf` and `ink`, which need numpy (1.26 and later); a script that
imports neither runs without it.

Each module's docstring says what it holds and when to use it:

- `png`: RGBA PNG writing and reading.
- `synth`: sound primitives, a loop's seam check and the WAV writer.
- `shapes`: discs, boxes and polygons, sampled into smooth-edged sprites.
- `colour`: `#rrggbb` text, a family file's palette, sRGB and linear
  light, compositing and ramps.
- `noise`: a hash of whole numbers, value noise, noise that tiles, cracks.
- `trace`: the 3-D trace: shapes along a view, facings, shading and baked
  normal maps.
- `sdf`: signed-distance models of named parts traced on numpy at several
  texels a px, one ray a texel, and a pool for a builder's frames.
- `ink`: a traced frame in flat ramp steps with ink round and between its
  parts, or a tile's dither and joints, and its normal map beside it.
- `rig`: limbs posed from their bones' lengths, a figure's proportions.
- `canvas`: pixel art as `{(x, y): symbol}`, shaded, composed and outlined
  before the palette turns it into pixels.
- `sheet`: sheets, clips, a builder's manifest fragment and derived maps.

A script in `tools/` turns bytecode off before importing it, so no
`__pycache__` lands in `tools/`, which every asset family's stamp may hash:

    import sys
    sys.dont_write_bytecode = True
    from toolkit import png, shapes

`tools/test_toolkit.py` holds its tests:
`python3 -B -m unittest discover -s tools -p 'test_*.py'`.
"""
