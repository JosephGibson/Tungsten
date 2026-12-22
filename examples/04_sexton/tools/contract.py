import json, re, sys
name = sys.argv[1]
game = sys.argv[2] if len(sys.argv) > 2 else 'examples/04_sexton'
family = json.load(open(f'{game}/tools/families/{name}.json'))
assets = family['assets']
got = {f'{section}.{key}': [e.get('frame'), e.get('count'), e.get('anchor'), e.get('filter'), e.get('emissive_mask'), e['expect']]
       for section, items in assets.items() for key, e in items.items()}
def sheet(frame, count, anchor, glow=None):
    return [frame, count, anchor, 'nearest', glow, {'size': frame, 'count': count, 'anchor': True}]
def sprite(size, anchor=None):
    return [None, None, anchor, 'nearest', None, {'size': size}]
def clip(**expect):
    return [None, None, None, None, None, expect]
def glow(*colours):
    return {'colors': list(colours)}
want, scenes, ramps, plays, shown = {}, set(), [], {}, False
if name == 'terrain':
    scenes = {'sheet', 'square', 'north_wall', 'south_wall', 'night'}
    ramps = ['Soot', 'Brass', 'Verdigris', 'Bone', 'Rust']
    want = {'sprites.town_ground': sprite([192, 96]), 'sprites.town_wall': sprite([192, 288])}
    shown = json.load(open(f'{game}/assets/tilesets/skeleton.json')).get('texels') == 3
if name == 'sexton':
    scenes = {'idle', 'walk', 'sprint', 'strike', 'day', 'lamplight'}
    ramps = ['Soot', 'Brass', 'Bone', 'Flesh', 'Rust', 'Oxblood', 'Gunmetal', 'Cyan', 'Shade']
    lens = glow('#0c86a0', '#2ccbe6', '#a8f6ff')
    for f in ['e', 'se', 's', 'sw', 'w', 'nw', 'n', 'ne']:
        want[f'sheets.sexton_idle_{f}'] = sheet([192, 240], 4, [96, 198], lens)
        want[f'sheets.sexton_walk_{f}'] = sheet([192, 240], 6, [96, 198], lens)
        want[f'sheets.sexton_sprint_{f}'] = sheet([192, 240], 8, [96, 198], lens)
        want[f'sheets.sexton_strike_{f}'] = sheet([336, 240], 5, [168, 204], lens)
        want[f'animations.sexton_idle_{f}'] = clip(frames=4, duration=240, looping=True)
        want[f'animations.sexton_walk_{f}'] = clip(frames=6, duration=64, looping=True)
        want[f'animations.sexton_sprint_{f}'] = clip(frames=8, duration=50, looping=True)
        want[f'animations.sexton_strike_{f}'] = clip(frames=5, durations=[60, 50, 50, 80, 110], looping=False)
        for c, n in [('idle', 4), ('walk', 6), ('sprint', 8), ('strike', 5)]:
            plays[f'sexton_{c}_{f}'] = [f'sexton_{c}_{f}_{i}' for i in range(n)]
if name == 'engine':
    scenes = {'sheet', 'running', 'silent', 'night'}
    ramps = ['Soot', 'Brass', 'Verdigris', 'Bone', 'Rust', 'Amber', 'Shade']
    want = {'sheets.engine_run': sheet([288, 384], 4, [144, 312], glow('#e0861a', '#ffb84a', '#ffe2a0')),
            'sprites.engine_silent': sprite([288, 384], [144, 312]),
            'animations.engine_run': clip(frames=4, duration=160, looping=True),
            'animations.engine_silent': clip(frames=1, looping=True)}
    plays = {'engine_run': [f'engine_run_{i}' for i in range(4)], 'engine_silent': ['engine_silent']}
if name == 'lamp':
    scenes = {'sheet', 'day', 'lit', 'dark'}
    ramps = ['Soot', 'Brass', 'Verdigris', 'Bone', 'Rust', 'Gaze', 'Shade']
    want = {'sprites.lamp': sprite([96, 216], [48, 198])}
if name in ('sexton', 'engine', 'lamp'):
    scale = json.load(open(f'{game}/assets/prefabs/{name}.json')).get('scale', [1, 1])
    shown = all(abs(s - 1 / 3) < 1e-6 for s in scale)
wrong = {k: [got.get(k), want.get(k)] for k in sorted(set(got) | set(want)) if got.get(k) != want.get(k)}
missing = scenes - {scene['name'] for scene in family['scenes']}
assert want and not wrong and not missing, [wrong, sorted(missing)]
assert family.get('texels') == 3 and shown, ['texels', family.get('texels'), 'shown at a third', shown]
direction = open(f'{game}/tools/direction.md', encoding='utf-8').read()
ramp = {m[1]: re.findall(r'#[0-9a-f]{6,8}', m[2]) for m in re.finditer(r'^  - \*\*(\w+)\*\* ((?:`#[0-9a-f]+` ?)+):', direction, re.M)}
colours = {colour for r in ramps for colour in ramp.get(r, [])}
assert all(ramp.get(r) for r in ramps) and set(family.get('palette', [])) == colours, 'palette'
unlit = [k for s in ('sprites', 'sheets') for k, e in assets.get(s, {}).items() if not e.get('normal_map')]
checks = family.get('checks', {})
off = [c for c in ('expect', 'palette', 'loops', 'lit')
       if checks.get(c) is False or (isinstance(checks.get(c), dict) and checks[c].get('skip'))]
lit = checks.get('lit')
assert not unlit and not off and isinstance(lit, dict) and all(k in lit for k in ('ambient', 'light', 'clip', 'dark')), [unlit, off, lit]
played = {k: [frame['sprite'] for frame in json.load(open(f"{game}/assets/{e['path']}"))['frames']]
          for k, e in assets.get('animations', {}).items()}
assert played == plays, {k: played.get(k) for k in sorted(set(played) | set(plays)) if played.get(k) != plays.get(k)}
