"""Focused source/format failures and byte determinism; run with unittest."""
import copy
import json
from pathlib import Path
import tempfile
import unittest
import wave

from art import PALETTE, STATUS_CLASSES, TOOLS, build_art, read_grid, validate_art, validate_palette
from generate import FAMILIES as ASSET_FAMILIES, CONTENT, ROOT, TEMPLATE, Stage, build, check_level_uses, entries_of, owners
from level import FAMILIES, background_tiles, build_level, opaque_tiles, terrain_cells, tiled_text, validate_level
from placement import MOST, SINK, Placed, floating, hangs, judge, stands, stream_kind


def tiles(v):
    """`v` as the floating check writes a place."""
    return ('%.4f' % v).rstrip('0').rstrip('.')


class AuthoringTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.images,cls.lit,cls.animations,_=build_art()
        cls.tiled,cls.source,_=build_level(cls.images,cls.lit)
        cls.ids={'ex10_'+n for n in cls.images}

    def test_palette_rejects_malformed_symbols_rgba_and_transparency(self):
        for palette in [{}, {'.': [0, 0, 0, 255]}, {'.': [0, 0, 0, 0], 'xx': [1, 2, 3, 255]}, {'.': [0, 0, 0, 0], 'x': [1, 2, 999, 255]}]:
            with self.assertRaises(ValueError):validate_palette(palette)

    def test_grid_dimensions_and_symbols(self):
        for bad in ['.\n'*64,('.'*64+'\n')*63,('?'*64+'\n')*64]:
            with self.assertRaises(ValueError):read_grid(bad)
        self.assertEqual(read_grid(('.'*64+'\n')*64).size,(64,64))

    def test_frame_palette_anchor_and_seams(self):
        validate_art(self.images,self.lit)
        bad=dict(self.images);bad['player']=bad['player'].copy();bad['player'].putpixel((0,0),bad['player'].getpixel((48,65)))
        with self.assertRaisesRegex(ValueError,'clipped'):validate_art(bad,self.lit)

    def test_waterfall_segments_tile_and_animation_wraps(self):
        from PIL import ImageChops
        for i in range(4):
            frame = self.images[f'waterfall_flow_{i}']
            self.assertEqual(frame.crop((0, 0, 64, 32)).tobytes(), frame.crop((0, 32, 64, 64)).tobytes())
            following = self.images[f'waterfall_flow_{(i + 1) % 4}']
            self.assertEqual(ImageChops.offset(frame, 0, 8).tobytes(), following.tobytes())

    def test_reject_collision_disagreement(self):
        tiled=copy.deepcopy(self.tiled);tiled['layers'][-1]['data'][0]=1
        with self.assertRaisesRegex(ValueError,'disagreement'):validate_level(self.source,tiled,self.ids)

    def test_motion_rejects_invalid_period_bounds_and_unsafe_spawn(self):
        # The map places no hazard today; the data may, so the test brings one.
        fire=dict(fire=True,position=[30,25],travel=[1,0],period=5,phase=0)
        for change,error in [({'period':0},'motion'),({'position':[-2,10]},'outside'),({'position':[6.5,35.5]},'spawn')]:
            source=copy.deepcopy(self.source);source['hazards']=[dict(fire,**change)]
            with self.assertRaisesRegex(ValueError,error):validate_level(source,self.tiled,self.ids)

    def test_walk_has_distinct_intermediates_and_fixed_foot_anchors(self):
        frames=self.animations['player_walk']['frames']
        self.assertEqual(len(frames),12)
        pixels=[self.images[f['sprite'].removeprefix('ex10_')].tobytes() for f in frames]
        self.assertEqual(len(set(pixels)),12)
        for frame in frames:
            self.assertEqual(self.images[frame['sprite'].removeprefix('ex10_')].getbbox()[3],93)

    def test_grounded_props_and_hanging_vegetation_meet_their_support(self):
        # Each supported prop on its support's drawn edge, what the terrain
        # tiles draw, not the cell's edge (01 (k)).
        tileset=self.tiled['tilesets'][0]
        catalog={tileset['firstgid']+t['id']:t['properties'][0]['value'].removeprefix('ex10_') for t in tileset['tiles']}
        terrain=next(l['data'] for l in self.tiled['layers'] if l['name']=='terrain')
        drawn=Placed(self.images,64);cols=self.source['cols']
        for i,g in enumerate(terrain):
            if g:drawn.add(catalog[g],i%cols*64,i//cols*64)
        for p in self.source['props']:
            if 'support' not in p:continue
            pts=drawn.points(p['sprite'].removeprefix('ex10_'),round(p['x']*64),round(p['y']*64))
            if p['anchor']=='ground':
                share,sink=stands(drawn.hit,pts);self.assertGreaterEqual(share,MOST,msg=str(p));self.assertLessEqual(sink,SINK,msg=str(p))
            elif p['anchor']=='wall':
                self.assertIsNone(judge('wall',drawn.hit,None,pts),msg=str(p))
            else:
                self.assertEqual(p['anchor'],'under',msg=str(p));self.assertGreaterEqual(hangs(drawn.hit,pts),MOST,msg=str(p))
        self.assertEqual(sum(p['sprite']=='ex10_arch_big' for p in self.source['props']),1)

    def test_floating_scenery_fails_the_build(self):
        source=json.loads((TOOLS/'level.json').read_text())
        gargoyle=next(p for p in source['props'] if p.get('anchor')=='wall' and 'support' not in p)
        gargoyle['y']-=2
        with self.assertRaisesRegex(ValueError,'floating'):build_level(self.images,self.lit,source)

    def test_shallow_collision_matches_alpha_and_never_uses_full_tile(self):
        layer=next(l['data'] for l in self.tiled['layers'] if l['name']=='collision')
        for x,y,width,height,wood in self.source['slab_colliders']:
            self.assertEqual(height,23);self.assertEqual(width,64)
            self.assertEqual(layer[int(y/64)*self.source['cols']+int(x/64)],0)
        for p in self.source['platforms']:
            if p['style'] not in FAMILIES:self.assertEqual(self.images[p['style']].getbbox(),(0,0,64,23))
        self.assertEqual(self.source['deck_depth'],23)

    def test_a_sprite_outside_the_terrain_touches_no_level_file(self):
        # A wholly opaque sprite no tile uses, first by name, and an enemy
        # frame's pixels made opaque: neither moves a tile ID, the map's
        # bytes or the opaque tiles' list.
        from PIL import Image
        def files(tiled, source, images):
            return tiled_text(tiled), opaque_tiles(images, tiled), source['tileset']
        before = files(self.tiled, self.source, self.images)
        frame = self.images['crawler_walk_0']
        for change in ({'aaa_unused': Image.new('RGBA', (64, 64), (9, 9, 9, 255))},
                       {'crawler_walk_0': Image.new('RGBA', frame.size, (200, 40, 40, 255))}):
            images = dict(self.images, **change)
            tiled, source, _ = build_level(images, self.lit)
            self.assertEqual(files(tiled, source, images), before, list(change))

    def layout(self, tiled, source, name):
        """`tiled`'s tile layers as `{layer: {cell: sprite}}`, its object
        layers without Tiled IDs, and the pixel points of what `prepare`
        sets on platform `name`: its props, whole ones included, orbs, tomes,
        crates, kegs and stones."""
        tileset = tiled['tilesets'][0]
        catalog = {tileset['firstgid'] + t['id']: t['properties'][0]['value'] for t in tileset['tiles']}
        cols, tile = tiled['width'], source['tile']
        cells = {l['name']: {(i % cols, i // cols): catalog[g] for i, g in enumerate(l['data']) if g}
                 for l in tiled['layers'] if l['type'] == 'tilelayer'}
        objects = [(l['name'], [{k: v for k, v in o.items() if k != 'id'} for o in l['objects']])
                   for l in tiled['layers'] if l['type'] == 'objectgroup']
        props = [p for p in source['props'] if p.get('support') == name]
        spots = [(p['x'], p['y']) for p in props]
        spots += [(p['left'], p['top']) for k in ('pickups', 'tomes') for p in source.get(k, []) if p['support'] == name]
        spots += [(p['x'], p['y']) for k in ('crates', 'kegs', 'stones') for p in source.get(k, []) if p['support'] == name]
        return cells, objects, {(round(x * tile), round(y * tile)) for x, y in spots}

    def test_a_terrain_change_moves_only_its_props(self):
        # A platform a tile wider, in the open (the ravine's first step, into
        # the second's column under the gorge's wall) and indoors (the
        # hollow's pact shelf, under the roof): tile cells change only within
        # its bounds and a cell around them, in every layer, both times in
        # the background too, and no object moves but what `prepare` sets on
        # it.
        for name, side in (('ravine_step_1', 'right'), ('pact_shelf', 'right')):
            source = json.loads((TOOLS / 'level.json').read_text())
            platform = next(p for p in source['platforms'] if p['name'] == name)
            platform[side] += 1 if side == 'right' else -1
            tiled, prepared, _ = build_level(self.images, self.lit, source)
            before, after = self.layout(self.tiled, self.source, name), self.layout(tiled, prepared, name)
            near = lambda c: platform['left'] - 1 <= c[0] <= platform['right'] and platform['row'] - 1 <= c[1] <= platform['bottom']
            for layer, cells in after[0].items():
                changed = {c for c in cells.keys() | before[0][layer].keys() if cells.get(c) != before[0][layer].get(c)}
                self.assertEqual(sorted(c for c in changed if not near(c)), [], f'{name}: {layer}')
                if layer in ('terrain', 'background'):
                    self.assertTrue(changed, f'{name}: {layer}')
            for (layer, old), (_, new) in zip(before[1], after[1]):
                self.assertEqual(len(old), len(new), f'{name}: {layer}')
                for a, b in zip(old, new):
                    if a != b:
                        self.assertEqual(dict(a, x=0, y=0), dict(b, x=0, y=0), f'{name}: {layer}')
                        self.assertIn((round(a['x']), round(a['y'])), before[2], f'{name}: {layer} {a}')
                        self.assertIn((round(b['x']), round(b['y'])), after[2], f'{name}: {layer} {b}')

    def test_open_starting_courtyard_has_unobstructed_launch_space(self):
        clearing=next(p for p in self.source['platforms'] if p['name']=='clearing')
        self.assertEqual(clearing['right']-clearing['left'],16)
        terrain=next(l['data'] for l in self.tiled['layers'] if l['name']=='terrain')
        for y in range(31,36):
            for x in range(4,9):self.assertEqual(terrain[y*self.source['cols']+x],0)
        # The start's wall (01 (k)): columns 0-1 rock from row 21, open air
        # over it.
        for x in range(2):
            for y in range(21):self.assertEqual(terrain[y*self.source['cols']+x],0)
            for y in range(21,36):self.assertNotEqual(terrain[y*self.source['cols']+x],0)

    def test_midnight_sky_and_moon_keep_clear_brightness_separation(self):
        sky=self.images['sky'];moon=self.images['moon']
        mean=sum(sum(px[:3])/3 for px in sky.get_flattened_data())/(sky.width*sky.height)
        self.assertLess(mean,25)
        self.assertGreater(moon.getpixel((32,32))[0],230)
        self.assertEqual(moon.getbbox(),(7,7,57,57))
        self.assertNotEqual(self.images['heart_full'].tobytes(),self.images['heart_empty'].tobytes())

    def test_small_ball_has_six_distinct_lit_frames(self):
        frames=self.animations['ball_small_spin']['frames']
        names=[f['sprite'].removeprefix('ex10_') for f in frames]
        self.assertEqual(len(set(self.images[n].tobytes() for n in names)),6)
        for name in names:
            self.assertIn(name,self.lit)
            self.assertNotEqual(self.images[name].tobytes(),self.images['ball'].tobytes())

    def lines_after(self, change):
        """The floating check's lines for a copy of the level that `change`
        edits in place."""
        source = copy.deepcopy(self.source)
        change(source)
        return floating(source, self.tiled, self.images)

    def judged_clean(self, anchor):
        """The first supported prop with `anchor` that the check passes."""
        found = {(line.split()[1], float(line.split()[2])) for line in floating(self.source, self.tiled, self.images)}
        for i, p in enumerate(self.source['props']):
            name = p['sprite'].removeprefix('ex10_')
            if p.get('anchor') == anchor and 'support' in p and (name, round(p['x'], 4)) not in found:
                return i, name
        self.fail('no clean ' + anchor + ' prop')

    def test_floating_lists_a_lifted_grounded_prop_as_stand(self):
        i, name = self.judged_clean('ground')
        def lift(source):
            source['props'][i]['y'] -= 8 / 64
        self.assertTrue(any(line.startswith(f'stand {name} ') for line in self.lines_after(lift)))

    def test_floating_lists_a_dropped_hung_prop_as_hang(self):
        i, name = self.judged_clean('under')
        def drop(source):
            source['props'][i]['y'] += 8 / 64
        self.assertTrue(any(line.startswith(f'hang {name} ') for line in self.lines_after(drop)))

    def pour(self, source, x=None):
        """The props of the pour stack at `x`, else of the first one of six
        segments or more that the check passes, top first."""
        stacks = {}
        for p in source['props']:
            if stream_kind((p['animation'] or p['sprite']).removeprefix('ex10_')) == 'pour':
                stacks.setdefault(p['x'], []).append(p)
        found = ' '.join(floating(self.source, self.tiled, self.images))
        for at, parts in sorted(stacks.items()):
            if at == x or (x is None and len(parts) >= 6 and f' {tiles(at)} ' not in found):
                return sorted(parts, key=lambda p: p['y'])
        self.fail('no such pour')

    def test_floating_lists_a_pour_short_of_its_surface(self):
        x = self.pour(self.source)[0]['x']
        def cut(source):
            source['props'].remove(self.pour(source, x)[-1])
        self.assertTrue(any(line.startswith(f'stream-short pour {tiles(x)} ') for line in self.lines_after(cut)))

    def test_floating_lists_a_gap_in_a_pour(self):
        x = self.pour(self.source)[0]['x']
        def cut(source):
            source['props'].remove(self.pour(source, x)[4])
        self.assertTrue(any(line.startswith(f'stream-gap pour {tiles(x)} ') for line in self.lines_after(cut)))

    def test_floating_lists_a_prop_with_no_anchor_and_no_class_as_unjudged(self):
        def add(source):
            source['props'].append(dict(sprite='ex10_lantern', x=60, y=34, depth='world', animation=None))
        self.assertIn('unjudged lantern 60 34 no anchor and in no list of scenery.py', self.lines_after(add))

    def test_floating_lists_a_whole_vine_dropped_off_its_support(self):
        # A vine drawn whole, dropped 16 px off the underside it hangs from:
        # judged as a prop, by its anchor.
        i, vine = next((i, p) for i, p in enumerate(self.source['props']) if p['sprite'] == 'ex10_vine_0_big')
        self.assertEqual(vine['anchor'], 'under')
        def drop(source):
            source['props'][i]['y'] += 16 / 64
        self.assertTrue(any(line.startswith(f"hang vine_0_big {tiles(vine['x'])} ") for line in self.lines_after(drop)))

    def test_floating_lists_a_parapet_moved_up_a_row(self):
        i, d = next((i, d) for i, d in enumerate(self.source['decorations']) if d['sprite'] == 'ex10_parapet_0')
        self.assertFalse(any(line.startswith('parapet ') for line in floating(self.source, self.tiled, self.images)))
        def lift(source):
            source['decorations'][i]['row'] -= 1
        self.assertTrue(any(line.startswith(f"parapet parapet_0 {d['col']} {d['row'] - 1} ") for line in self.lines_after(lift)))

    def test_floating_lists_an_unknown_decoration_sprite_as_unjudged(self):
        def add(source):
            source['decorations'].append(dict(col=60, row=30, layer='background', sprite='ex10_lantern'))
        self.assertIn('unjudged lantern 60 30 a decoration in no structure', self.lines_after(add))

    def test_pit_has_clear_interior_and_four_tile_shell(self):
        cols=self.source['cols'];pit=self.source['pit']
        collision=next(l['data'] for l in self.tiled['layers'] if l['name']=='collision')
        left,right,rim,floor=pit['left'],pit['right'],pit['rim'],pit['floor']
        for y in range(rim,floor):
            for x in range(left,right):self.assertEqual(collision[y*cols+x],0)
            for x in list(range(left-4,left))+list(range(right,right+4)):
                self.assertNotEqual(collision[y*cols+x],0)
        for y in range(floor,floor+4):
            for x in range(left-4,right+4):self.assertNotEqual(collision[y*cols+x],0)
        self.assertGreater(self.source['kill_row'],floor)

    def pit_chamber(self, **change):
        """The level with the pit's clear interior as its one chamber,
        `change` over the chamber's bounds."""
        pit = self.source['pit']
        chamber = dict(name='pit', left=pit['left'], right=pit['right'], top=pit['rim'], floor=pit['floor'])
        source = copy.deepcopy(self.source)
        source['chambers'] = [dict(chamber, **change)]
        return source

    def test_a_chamber_validates_and_draws_the_caves_rock_behind_its_open_cells(self):
        source = self.pit_chamber()
        validate_level(source, self.tiled, self.ids)
        chamber = source['chambers'][0]
        cells = terrain_cells(source)
        drawn = background_tiles(source, cells, source['props'])
        before = background_tiles(self.source, cells, self.source['props'])
        open_ = [(x, y) for x in range(chamber['left'], chamber['right'])
                 for y in range(chamber['top'], chamber['floor']) if (x, y) not in cells]
        self.assertTrue(open_)
        self.assertTrue(all(drawn[c].startswith('cave_back_') for c in open_))
        self.assertFalse(any(c in before for c in open_), 'none without the chamber')

    def test_a_chamber_refuses_a_wall_inside_it_and_an_open_floor(self):
        pit = self.source['pit']
        for change, error in [({'left': pit['left'] - 1}, 'a wall inside it'),
                              ({'floor': pit['floor'] - 1}, 'open at its floor or sides')]:
            with self.assertRaisesRegex(ValueError, error):
                validate_level(self.pit_chamber(**change), self.tiled, self.ids)


class FamilyTests(unittest.TestCase):
    """The families' files in `families/`, each running `generate.py` as
    `tungsten asset build` does, and their builds."""

    # The briefs: family files with no builder yet, their files placeholders.
    BRIEFS = {'items'}

    def test_each_family_has_a_file_that_runs_its_build(self):
        # A file for each of the generator's families, `checks` and each
        # brief: a generator family's builder runs this script's build of it
        # over the stage, its inputs are all of tools/'s code and data, the
        # level and the content never lock, and `checks` uses every
        # generator family; a brief has no builder and never locks.
        files = {p.stem: json.loads(p.read_text()) for p in (TOOLS / 'families').glob('*.json')}
        self.assertEqual(set(files), {*ASSET_FAMILIES, 'checks', *self.BRIEFS})
        for name, family in files.items():
            with self.subTest(name):
                if name in self.BRIEFS:
                    # Its files placeholders, as the inventory holds them,
                    # and outside `checks`.
                    self.assertNotIn('builder', family)
                    self.assertIs(family['lock'], False)
                    self.assertNotIn(name, files['checks']['uses'])
                    paths = [f"assets/{entry['path']}" for section in family['assets'].values()
                             for entry in section.values()]
                    held = json.loads((TOOLS / 'outputs.json').read_text())[name]
                    self.assertEqual((held['files'], held['placeholders']), ([], sorted(paths)))
                    continue
                self.assertEqual(family['builder'], ['python3', '-B', 'tools/generate.py', '--family', name,
                                                     '--out', '{out}', '--stage', '{stage}'])
                self.assertEqual(family['inputs'][:5], ['tools/*.py', 'tools/*.json', 'tools/content/**/*',
                                                        'tools/shaders/**/*', 'tools/requirements.txt'])
                self.assertEqual(family.get('lock', True), name not in ('level', 'content'))
        self.assertEqual(sorted(files['checks']['uses']), sorted(ASSET_FAMILIES))

    def test_a_family_builds_the_files_and_entries_the_game_holds(self):
        # The stones and the bodies, each built alone over the tree: the
        # files the inventory gives them, a PNG's pixels and anything else's
        # bytes as the game holds them, and their fragment's entries the
        # inventory's, as the manifest holds them with their family file's
        # `expect` blocks.
        from PIL import Image
        manifest = entries_of(json.loads((ROOT / 'assets/manifest.json').read_text()))
        inventory = json.loads((TOOLS / 'outputs.json').read_text())
        for name in ('stones', 'bodies'):
            with self.subTest(name), tempfile.TemporaryDirectory() as temp:
                out = Path(temp)
                build(name, out, Stage(ROOT))
                files = sorted(p.relative_to(out).as_posix() for p in out.rglob('*') if p.is_file())
                self.assertEqual(files, sorted([*inventory[name]['files'], 'assets/manifest.json']))
                for path in inventory[name]['files']:
                    if path.endswith('.png'):
                        with Image.open(out / path) as made, Image.open(ROOT / path) as held:
                            self.assertEqual((made.size, made.convert('RGBA').tobytes()),
                                             (held.size, held.convert('RGBA').tobytes()), path)
                    else:
                        self.assertEqual((out / path).read_bytes(), (ROOT / path).read_bytes(), path)
                fragment = entries_of(json.loads((out / 'assets/manifest.json').read_text()))
                self.assertEqual(sorted('.'.join(place) for place in fragment), inventory[name]['entries'])
                expect = json.loads((TOOLS / 'families' / f'{name}.json').read_text()).get('expect', {})
                held = {place: dict(entry, **({'expect': expect['.'.join(place)]} if '.'.join(place) in expect else {}))
                        for place, entry in fragment.items()}
                self.assertEqual(held, {place: manifest[place] for place in fragment})

    def test_the_shells_screen_files_are_the_templates(self):
        # The content family copies the template's `ui_screens`, the section
        # and its files byte for byte, as `just repo-check` holds them, and
        # 01's own beside them: `content/ui/<id>.json`, verbatim, as the
        # screen `<id>` at `ui/game/<id>.json`.
        screens = json.loads((TEMPLATE / 'assets/manifest.json').read_text())['ui_screens']
        own = {source.stem: source for source in (CONTENT / 'ui').glob('*.json')}
        self.assertTrue(screens)
        self.assertTrue(own)
        with tempfile.TemporaryDirectory() as temp:
            out = Path(temp)
            build('content', out, Stage(ROOT))
            made = json.loads((out / 'assets/manifest.json').read_text())['ui_screens']
            self.assertEqual({name: made.get(name) for name in screens}, screens)
            self.assertEqual({name: entry for name, entry in made.items() if name not in screens},
                             {name: {'path': f'ui/game/{name}.json'} for name in own})
            for entry in screens.values():
                path = 'assets/' + entry['path']
                self.assertEqual((out / path).read_bytes(), (TEMPLATE / path).read_bytes())
            for name, source in own.items():
                self.assertEqual((out / f'assets/ui/game/{name}.json').read_bytes(), source.read_bytes())

    def test_a_build_reads_the_stage_over_the_tree(self):
        # A file the stage holds is read there, as the level's tileset record
        # is once the level has built, and any other from the tree, as the
        # stage lacks a rebuilt family's former files until it finishes.
        with tempfile.TemporaryDirectory() as temp:
            stage = Path(temp)
            (stage / 'tools').mkdir()
            (stage / 'tools/tileset.json').write_text('{}')
            self.assertEqual(Stage(stage).path('tools/tileset.json'), stage / 'tools/tileset.json')
            self.assertEqual(Stage(stage).path('tools/level.json'), TOOLS / 'level.json')
            self.assertEqual(Stage(stage).path('assets/sprites/boot_dot.png'), ROOT / 'assets/sprites/boot_dot.png')

    def test_the_level_reading_art_of_a_family_it_does_not_use_fails_the_checks(self):
        # Ownership is the inventory's under this build's fragments: a
        # troll's sprite the level reads fails the checks, naming the troll;
        # given to the terrain by this build's fragments, the troll's own
        # without it, it passes.
        with tempfile.TemporaryDirectory() as temp:
            outs = Path(temp)
            with self.assertRaisesRegex(ValueError, 'the level reads the art of troll:'):
                check_level_uses(owners(outs), {'troll_idle_0'})
            for family, sprites in (('terrain', {'ex10_troll_idle_0': {'path': 'sprites/troll_idle_0.png'}}),
                                    ('troll', {})):
                (outs / family / 'assets').mkdir(parents=True)
                (outs / family / 'assets/manifest.json').write_text(json.dumps({'sprites': sprites}))
            check_level_uses(owners(outs), {'troll_idle_0'})


# e01foes' contract, the files its families own as the game reads them, as
# far as `expect` cannot state it: each clip's frames by name and its
# left-facing twin, mirrored, the crawler's reach, and each sound's file,
# looping and volume. Each clip's timing and its frames' size and feet, each
# particle config's cap and each sound's seconds are its families' `expect`
# blocks (`families/`), which `tungsten check` holds. Its placeholders pass
# it, and so must its art.
ASSETS = TOOLS.parent / 'assets'
FOE_CLIPS = {
    'crawler_walk': (6, True), 'crawler_windup': (4, True), 'crawler_lunge': (3, True),
    'crawler_recover': (3, True), 'crawler_scared': (4, True), 'crawler_retreat': (6, True),
    'crawler_hop': (3, True), 'crawler_snowball_windup': (4, True), 'crawler_snowball_throw': (3, True),
    'snowball': (4, False), 'snowball_burst': (6, False),
    'beetle_paw': (8, True), 'beetle_charge': (4, True), 'charge_streak': (4, True),
    'goblin_dash_windup': (2, True), 'goblin_dash': (4, True), 'goblin_panic': (6, True),
}
FOE_SOUNDS = ('beetle_paw', 'beetle_plough', 'crawler_retreat', 'crawler_hop', 'snowball_throw',
              'snowball_burst', 'goblin_crouch', 'goblin_dash', 'goblin_yelp')


class FoeContractTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.manifest = json.loads((ASSETS / 'manifest.json').read_text())

    def sprite(self, name):
        from PIL import Image
        with Image.open(ASSETS / self.manifest['sprites'][name]['path']) as im:
            return im.convert('RGBA')

    def clip(self, name):
        return json.loads((ASSETS / self.manifest['animations'][name]['path']).read_text())

    def test_every_clip_keeps_its_frames_and_twin(self):
        from PIL import ImageOps
        for clip, (count, twinned) in FOE_CLIPS.items():
            sprites = [f['sprite'] for f in self.clip('ex10_' + clip)['frames']]
            self.assertEqual(sprites, [f'ex10_{clip}_{i}' for i in range(count)], clip)
            self.assertEqual('ex10_' + clip + '_left' in self.manifest['animations'], twinned, clip)
            if twinned:
                left = self.clip('ex10_' + clip + '_left')
                self.assertEqual([f['sprite'] for f in left['frames']], [s + '_left' for s in sprites], clip)
                for name in sprites:
                    self.assertEqual(self.sprite(name + '_left').tobytes(), ImageOps.mirror(self.sprite(name)).tobytes(), name)

    def test_the_crawler_walk_reaches_thirty_to_thirty_two_pixels_each_side(self):
        # Lightning meets a crawler within 32 px of its centre, x 32 on its
        # 64 px frame, which bounds the reach (`KindInfo::strike`).
        boxes = [self.sprite(f'ex10_crawler_walk_{i}').getbbox() for i in range(6)]
        self.assertGreaterEqual(32 - min(b[0] for b in boxes), 30)
        self.assertGreaterEqual(max(b[2] for b in boxes) - 32, 30)

    def test_sounds_keep_their_files_and_volumes(self):
        for name in FOE_SOUNDS:
            sound = self.manifest['sounds'][f'ex10_{name}_sfx']
            self.assertEqual(sound['path'], f'sounds/{name}.wav')
            self.assertFalse(sound['looping'], name)
            self.assertTrue(.4 <= sound['volume'] <= .75, name)


# e01sfx's contract, the files its families own as the game reads them, as
# far as `expect` cannot state it: the shock overlay's four frames a class,
# and each sound's file, quietest and loudest volume and whether it loops.
# Each sprite's size, each particle config's cap and each sound's seconds are
# its families' `expect` blocks. Its placeholders pass it, and so must its
# art.
SFX_SOUNDS = {
    'ground_strike': (.35, .8, False),
    'player_tick': (.2, .4, False),
    'crate_break': (.35, .8, False),
    'thunder': (.35, .8, False),
    'fire_crackle': (.35, .8, True),
}


class EffectsContractTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.manifest = json.loads((ASSETS / 'manifest.json').read_text())

    def test_the_overlay_keeps_four_frames_a_class(self):
        for name in STATUS_CLASSES:
            self.assertNotIn(f'ex10_status_crackle_{name}_4', self.manifest['sprites'], name)

    def test_sounds_keep_their_files_volumes_and_loops(self):
        for name, (quietest, loudest, looping) in SFX_SOUNDS.items():
            sound = self.manifest['sounds'][f'ex10_{name}_sfx']
            self.assertEqual(sound['path'], f'sounds/{name}.wav')
            self.assertEqual(sound['looping'], looping, name)
            self.assertTrue(quietest <= sound['volume'] <= loudest, name)


# e01hollow's contract, the files its families own as the game reads them, as
# far as `expect` cannot state it: no sprite past a family's count, and each
# sound's file, quietest and loudest volume. Each sprite's size, each stone's
# lowest opaque row on its body box's bottom, each particle config's cap and
# each sound's seconds are its families' `expect` blocks. Its placeholders
# pass it, and so must its art.
HOLLOW_FAMILIES = {'geyser_sputter_': 4, 'geyser_plume_': 6, 'stone_small_': 2, 'stone_medium_': 2, 'stone_large_': 2}
HOLLOW_SOUNDS = {'geyser_sputter': (.15, .7), 'geyser_erupt': (.15, .7), 'stone_knock': (.3, .7)}


class HollowContractTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.manifest = json.loads((ASSETS / 'manifest.json').read_text())

    def test_sprite_families_keep_their_counts(self):
        for family, count in HOLLOW_FAMILIES.items():
            self.assertNotIn(f'ex10_{family}{count}', self.manifest['sprites'], family)

    def test_sounds_keep_their_files_and_volumes(self):
        for name, (quietest, loudest) in HOLLOW_SOUNDS.items():
            sound = self.manifest['sounds'][f'ex10_{name}_sfx']
            self.assertEqual(sound['path'], f'sounds/{name}.wav')
            self.assertFalse(sound['looping'], name)
            self.assertTrue(quietest <= sound['volume'] <= loudest, name)


# e01flask's contract, the files its families own as the game reads them, as
# far as `expect` cannot state it: no sprite past a family's count, the
# flask's clips' frames by name and no twin, the armoured troll's clips frame
# for frame the troll's and twinned, and each sound's file, a length above
# nothing and its volume. Each sprite's size, the flask's clips' timing, the
# armoured frames' 128 px and their feet on row 124, each particle config's
# cap and each sound's longest seconds are its families' `expect` blocks. Its
# placeholders pass it, and so must its art.
FLASK_FAMILIES = {'toxic_flask_': 4, 'toxic_flask_burst_': 6, **{f'status_poison_{name}_': 4 for name in STATUS_CLASSES}}
FLASK_CLIPS = {'toxic_flask': 4, 'toxic_flask_burst': 6}
TROLL_CLIPS = ('idle', 'walk', 'windup', 'slam', 'pickup', 'throw', 'swipe_windup', 'swipe')
FLASK_SOUNDS = ('flask_throw', 'flask_burst', 'poisoned', 'corroded')


class FlaskContractTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.manifest = json.loads((ASSETS / 'manifest.json').read_text())

    def sprite(self, name):
        from PIL import Image
        with Image.open(ASSETS / self.manifest['sprites']['ex10_' + name]['path']) as im:
            return im.convert('RGBA')

    def clip(self, name):
        return json.loads((ASSETS / self.manifest['animations']['ex10_' + name]['path']).read_text())

    def test_sprite_families_keep_their_counts(self):
        for family, count in FLASK_FAMILIES.items():
            self.assertNotIn(f'ex10_{family}{count}', self.manifest['sprites'], family)

    def test_the_flask_clips_keep_their_frames(self):
        for clip, count in FLASK_CLIPS.items():
            self.assertEqual([f['sprite'] for f in self.clip(clip)['frames']],
                             [f'ex10_{clip}_{i}' for i in range(count)], clip)
            self.assertNotIn(f'ex10_{clip}_left', self.manifest['animations'], clip)

    def test_the_armoured_troll_clips_match_the_trolls(self):
        from PIL import ImageOps
        for clip in TROLL_CLIPS:
            plain, armoured = self.clip(f'troll_{clip}'), self.clip(f'troll_armoured_{clip}')
            self.assertEqual(armoured['looping'], plain['looping'], clip)
            self.assertEqual([f['duration_ms'] for f in armoured['frames']],
                             [f['duration_ms'] for f in plain['frames']], clip)
            left = self.clip(f'troll_armoured_{clip}_left')
            for i, frame in enumerate(armoured['frames']):
                name = f'troll_armoured_{clip}_{i}'
                self.assertEqual(frame['sprite'], 'ex10_' + name)
                self.assertEqual(left['frames'][i]['sprite'], f'ex10_{name}_left')
                self.assertEqual(self.sprite(name + '_left').tobytes(), ImageOps.mirror(self.sprite(name)).tobytes(), name)

    def test_sounds_keep_their_files_and_volumes(self):
        for name in FLASK_SOUNDS:
            sound = self.manifest['sounds'][f'ex10_{name}_sfx']
            self.assertEqual(sound['path'], f'sounds/{name}.wav')
            self.assertFalse(sound['looping'], name)
            self.assertTrue(.3 <= sound['volume'] <= .8, name)
            with wave.open(str(ASSETS / sound['path']), 'rb') as wav:
                self.assertGreater(wav.getnframes(), 0, name)



# e01flask's round 2: Corrosive's reaction by the body it covers, and the
# stripped clips the game shows once it has taken a beetle or an armoured
# troll, each frame for frame its plain clip's. The reaction's sizes and
# timing are the effects' `expect` blocks.
REACTION_CLIPS = {'corrode_reaction_medium': 10, 'corrode_reaction_large': 10}
STRIPPED_CLIPS = {'beetle': ('walk', 'paw', 'charge'), 'troll': TROLL_CLIPS}


class CorrodedContractTests(unittest.TestCase):
    setUpClass = classmethod(FlaskContractTests.setUpClass.__func__)
    sprite = FlaskContractTests.sprite
    clip = FlaskContractTests.clip

    def test_the_reaction_clips_keep_their_frames(self):
        for clip, count in REACTION_CLIPS.items():
            self.assertEqual([f['sprite'] for f in self.clip(clip)['frames']],
                             [f'ex10_{clip}_{i}' for i in range(count)], clip)
            self.assertNotIn(f'ex10_{clip}_left', self.manifest['animations'], clip)

    def test_the_stripped_clips_match_their_plain_clips(self):
        from PIL import ImageOps
        for kind, clips in STRIPPED_CLIPS.items():
            for clip in clips:
                plain, stripped = self.clip(f'{kind}_{clip}'), self.clip(f'{kind}_stripped_{clip}')
                self.assertEqual(stripped['looping'], plain['looping'], clip)
                self.assertEqual([f['duration_ms'] for f in stripped['frames']],
                                 [f['duration_ms'] for f in plain['frames']], clip)
                for i, frame in enumerate(stripped['frames']):
                    name = f'{kind}_stripped_{clip}_{i}'
                    self.assertEqual(frame['sprite'], 'ex10_' + name)
                    im, twin = self.sprite(name), self.sprite(name + '_left')
                    self.assertEqual(im.size, self.sprite(f'{kind}_{clip}_{i}').size, name)
                    self.assertEqual(twin.tobytes(), ImageOps.mirror(im).tobytes(), name)


if __name__=='__main__':unittest.main()
