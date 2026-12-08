"""The game's generation toolkit: the primitives its asset scripts draw and
synthesize from, on Python's standard library alone (3.10 and later).

Each module's docstring says what it holds and when to use it:

- `png`: RGBA PNG writing and reading.
- `synth`: sound primitives, a loop's seam check and the WAV writer.
- `shapes`: discs, boxes and polygons, sampled into smooth-edged sprites.
- `colour`: `#rrggbb` text, a family file's palette, sRGB and linear
  light, and compositing.

A script in `tools/` turns bytecode off before importing it, so no
`__pycache__` lands in `tools/`, which every asset family's stamp may hash:

    import sys
    sys.dont_write_bytecode = True
    from toolkit import png, shapes

`tools/test_toolkit.py` holds its tests:
`python3 -B -m unittest discover -s tools -p 'test_*.py'`.
"""
