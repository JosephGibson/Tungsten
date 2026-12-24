#!/usr/bin/env python3
"""Deterministic offline authoring: each family's builder, which `tungsten
asset build` runs as its file in `families/` says; never invoked by Cargo or
the engine."""
import argparse
import io
import json
from pathlib import Path
import re

from PIL import __version__ as pillow_version
from art import TOOLS, art_families, auxiliary, build_art, relief, validate_sets, validate_sprites
from effects import LINEAR_FILTER
from level import build_level, opaque_tiles, tiled_text
from pixels import grade, outline, ramp, shade, to_image
from placement import floating
from sfx import HAND_AUTHORED_SOUNDS, LOOPS, MUSIC, SOUNDS, build_sounds, seam_problem

ROOT=TOOLS.parent
# The template whose shell 01 copies: its fonts come with it, copied byte
# for byte so `tungsten asset build --check` catches drift, and its theme in 01's own colours. The
# kit's hit flash is the engine's material (redo 7.11), so neither game ships
# one.
TEMPLATE=ROOT.parent.parent/'templates'/'basic'
SHELL_ASSETS=('fonts/Inter/Inter-Regular.ttf','fonts/Inter/LICENSE.txt',
    'fonts/SourceSerif4/SourceSerif4-Regular.ttf','fonts/SourceSerif4/LICENSE.txt')
# 01's theme (01 (h); its background and surface darker in 01 (i)): the
# template's text, every colour of the template's mapped to 01's, darker
# backgrounds and a vivid purple, so new template keys still arrive and
# `just repo-check` holds its structure to the template's. A template
# colour the map lacks stops the generator, named.
THEME='ui/themes/shell.json'
THEME_COLORS={
    '#0b0c10':'#020306',  # the background and accent text, a pressed button's text and toggle, the slider's border
    '#15171d':'#060812',  # the surface
    '#1e2129':'#11142a',  # a hovered or focused fill
    '#646b7a':'#5c6594',  # the border and the slider
    '#e9ebf1':'#e8eaf6',  # text
    '#a3a9b6':'#a3aac8',  # muted text
    '#f0a830':'#a46cff',  # the accent
    '#ffd36b':'#cbb0ff',  # focus
    '#6c7280':'#666d92',  # disabled text
    '#ff6b6b':'#ff6b78',  # danger
    '#000000':'#000000',  # an empty save's ground, clear
}


def themed(text):
    """The template's theme `text` in 01's colours: each `#rrggbb`, an
    `#rrggbbaa`'s alpha kept, through `THEME_COLORS`."""
    def mapped(match):
        rgb,alpha=match.group(1).lower(),match.group(2) or ''
        if rgb not in THEME_COLORS:raise ValueError(f'{THEME}: template colour {rgb} has no colour of 01\'s (THEME_COLORS)')
        return THEME_COLORS[rgb]+alpha
    return re.sub(r'(#[0-9a-fA-F]{6})([0-9a-fA-F]{2})?\b',mapped,text)
SHELL_SECTIONS=('fonts','font_families','font_fallback','ui_themes','ui_screens','boot')
# The boot splash's one disc (`D-265`), which the `boot` group names as its
# logo: the shell's only sprite, under the template's ID.
SHELL_SPRITES=('boot_dot',)
# 01's own face beside the template's: Source Serif 4 Bold, under the same
# licence as its Regular, for the area titles, from the repository's fonts.
SERIF_BOLD=ROOT.parent.parent/'assets'/'fonts'/'SourceSerif4'/'static'/'SourceSerif4-Bold.ttf'
# Prefab, data, room and screen sources, copied verbatim under assets/ and
# listed by file: `prefabs/<id>.json`, `data/<kind>/<id>.json`,
# `rooms/<id>.json`, `tilesets/<id>.json`, and `ui/<id>.json` as the screen
# `<id>` at `ui/game/<id>.json`.
CONTENT=TOOLS/'content'
# Named sprite points, in source pixels from the frame's top-left, which a
# status look's particles follow (7.13a): a keg's fuse tip, the cord shorter
# in each lit frame, and a goblin's bomb's, which the bomb's turn carries.
SPRITE_POINTS={'powder_keg':{'fuse':[38,1]},
    **{f'powder_keg_lit_{i}':{'fuse':tip} for i,tip in enumerate([[38,1],[40,3],[41,6],[39,8]])},
    **{f'goblin_bomb_{i}':{'fuse':[10.5,.5]} for i in range(2)}}


def particle_configs():
    def config(sprite,cap,rate,lifetime,speed,scale,direction=(0,-1),spread=65,burst=False):
        return dict(sprite='ex10_'+sprite,max_alive=cap,seed=48657,blend='alpha',
            emission=dict(kind='burst',count=rate,once=True) if burst else dict(kind='continuous',rate_hz=rate),
            lifetime=dict(min=lifetime*.65,max=lifetime),initial_velocity=dict(kind='cone',direction=list(direction),spread_deg=spread,speed=dict(min=speed*.4,max=speed)),
            gravity=[0,10],drag_per_sec=.8,start_scale=dict(min=scale*.5,max=scale),
            scale_over_life=[[0,.7],[.25,1],[1,.2]],alpha_over_life=[[0,0],[.1,.8],[.65,.6],[1,0]],
            color_over_life=[[0,[1,1,1,1]],[1,[.6,.75,.85,1]]])
    configs={
        'landing_dust':config('dust',12,12,.5,180,.4,spread=155,burst=True),
        'double_jump':config('spark',18,18,.45,240,.24,spread=360,burst=True),
        'jump_puff':config('dust',8,8,.35,120,.3,spread=155,burst=True),
        # A beetle's charge (M79): a few low brown puffs at its feet.
        'charge_dust':config('dust',40,5,.45,90,.34,direction=(0,-1),spread=150,burst=True),
        'fire_trail':config('spark',40,36,1.0,115,.23,spread=95),
        'torch_embers':config('spark',24,8,2.5,60,.12),
        'waterfall_spray':config('droplet',64,32,1.5,170,.18,spread=110),
        'wind_motes':config('mote',16,4,3,45,.1,direction=(1,-.2),spread=25),
        'ball_explosion':config('spark',24,24,.55,310,.24,spread=360,burst=True),
        'small_ball_impact':config('spark',18,18,.5,230,.17,spread=360,burst=True),
        # A third of 01 (a)'s sparks a hole, so three open holes fit the budget.
        'black_hole':config('spark',300,180,1.4,260,.18,spread=360)}
    configs['double_jump'].update(initial_velocity=dict(kind='radial',speed=dict(min=130,max=240)),gravity=[0,80],color_over_life=[[0,[1,.95,.6,1]],[1,[1,.6,.15,0]]])
    configs['black_hole'].update(initial_velocity=dict(kind='radial',speed=dict(min=100,max=260)),
        lifetime=dict(min=1.5,max=1.9),gravity=[0,0],drag_per_sec=0,
        angular_velocity=dict(min=3,max=10),start_scale=dict(min=.06,max=.22),
        scale_over_life=[[0,.45],[.15,1],[.75,.6],[1,.05]],
        alpha_over_life=[[0,0],[.08,.9],[.8,.85],[1,0]],
        color_over_life=[[0,[.55,.8,1,1]],[.25,[.62,.35,1,1]],[.5,[1,.3,.8,1]],[.72,[1,.55,.18,1]],[.9,[1,.95,.8,1]],[1,[.4,.1,.5,1]]])
    # A pulse of five every 0.06 s while it charges, its longest puff
    # overlapping eight pulses: one look's emitter holds what one a puff did.
    configs['charge_dust'].update(emission=dict(kind='pulse',count_per_pulse=5,interval_sec=.06),gravity=[0,40],drag_per_sec=1.6,color_over_life=[[0,[.66,.54,.4,1]],[1,[.42,.34,.26,0]]])
    configs['ball_explosion'].update(initial_velocity=dict(kind='radial',speed=dict(min=90,max=310)),gravity=[0,180],color_over_life=[[0,[1,.9,.4,1]],[.4,[1,.42,.08,1]],[1,[.35,.1,.06,0]]])
    # Warm flame bodies and finer, longer-lived torch embers; both rise.
    fire_ramp=[[0,[1,1,.8,1]],[.18,[1,.85,.25,1]],[.45,[1,.38,.035,1]],
        [.75,[.7,.09,.015,1]],[1,[.18,.025,.04,0]]]
    configs['fire_trail'].update(sprite='ex10_flame_glow',gravity=[0,-130],drag_per_sec=.3,
        lifetime=dict(min=.35,max=1.15),start_scale=dict(min=.16,max=.5),
        initial_velocity=dict(kind='cone',direction=[0,-1],spread_deg=55,speed=dict(min=45,max=145)),
        angular_velocity=dict(min=-1.8,max=1.8),color_over_life=fire_ramp,
        scale_over_life=[[0,.55],[.16,1],[.6,.65],[1,.04]])
    configs['torch_embers'].update(gravity=[0,-75],drag_per_sec=.25,
        lifetime=dict(min=.5,max=2.2),start_scale=dict(min=.045,max=.2),
        initial_velocity=dict(kind='cone',direction=[0,-1],spread_deg=40,speed=dict(min=24,max=100)),
        angular_velocity=dict(min=-4,max=4),color_over_life=fire_ramp,
        scale_over_life=[[0,.6],[.12,1],[.65,.45],[1,.04]])
    configs['small_ball_impact'].update(initial_velocity=dict(kind='radial',speed=dict(min=80,max=230)),
        gravity=[0,180],drag_per_sec=1.5,lifetime=dict(min=.22,max=.5),
        alpha_over_life=[[0,0],[.06,1],[.5,.85],[1,0]],
        color_over_life=[[0,[1,1,1,1]],[.6,[1,1,1,1]],[1,[.45,.45,.45,0]]])
    configs['waterfall_spray']['gravity']=[0,260]
    # Burning-ball wisps and sparks: 64 pool pairs stay near half the global
    # 2,048 budget, leaving room for blasts and impacts over a burning pit.
    configs['ball_burn']=dict(configs['fire_trail'],max_alive=12,
        emission=dict(kind='continuous',rate_hz=20),gravity=[0,-180],
        lifetime=dict(min=.22,max=.5),start_scale=dict(min=.08,max=.2),
        alpha_over_life=[[0,0],[.06,.75],[.45,.5],[1,0]],
        initial_velocity=dict(kind='cone',direction=[0,-1],spread_deg=50,speed=dict(min=40,max=110)))
    configs['ball_burn_embers']=dict(configs['torch_embers'],max_alive=6,
        emission=dict(kind='continuous',rate_hz=8),gravity=[0,-100],drag_per_sec=.6,
        lifetime=dict(min=.5,max=1.2),start_scale=dict(min=.045,max=.11),
        alpha_over_life=[[0,0],[.04,1],[.7,.8],[1,0]],
        initial_velocity=dict(kind='cone',direction=[0,-1],spread_deg=90,speed=dict(min=90,max=230)))
    # The fireball hazard leaks licking flames upward and molten drips downward.
    # `ball_burn` above was copied from the earlier trail and keeps those values.
    ember_ramp = [[0, [1, .98, .86, 1]], [.2, [1, .8, .32, 1]], [.5, [.98, .42, .1, 1]],
                  [.8, [.62, .11, .06, 1]], [1, [.2, .04, .05, 0]]]
    configs['fire_trail'].update(
        max_alive=32, emission=dict(kind='continuous', rate_hz=56),
        lifetime=dict(min=.3, max=.8), start_scale=dict(min=.16, max=.42),
        initial_velocity=dict(kind='cone', direction=[0, -1], spread_deg=100,
                              speed=dict(min=25, max=110)),
        gravity=[0, -170], drag_per_sec=.9, angular_velocity=dict(min=-2.5, max=2.5),
        scale_over_life=[[0, .45], [.18, 1], [.65, .6], [1, .05]],
        alpha_over_life=[[0, 0], [.07, .95], [.55, .75], [1, 0]], color_over_life=ember_ramp)
    configs['fireball_drips'] = dict(
        configs['fire_trail'], max_alive=16, emission=dict(kind='continuous', rate_hz=18),
        lifetime=dict(min=.5, max=1.0), start_scale=dict(min=.07, max=.15),
        initial_velocity=dict(kind='cone', direction=[0, 1], spread_deg=150,
                              speed=dict(min=30, max=140)),
        gravity=[0, 480], drag_per_sec=.4, angular_velocity=dict(min=0, max=0),
        scale_over_life=[[0, 1], [.7, .75], [1, .2]],
        alpha_over_life=[[0, 0], [.05, 1], [.7, .9], [1, 0]])
    # Wind motes are fireflies: they drift, wander and blink yellow-green.
    configs['wind_motes'].update(
        initial_velocity=dict(kind='cone', direction=[1, -0.2], spread_deg=120, speed=dict(min=10, max=34)),
        gravity=[0, -4], drag_per_sec=0.4, start_scale=dict(min=.06, max=.11),
        alpha_over_life=[[0, 0], [.12, 1], [.3, .2], [.48, 1], [.66, .15], [.84, .9], [1, 0]],
        color_over_life=[[0, [.82, 1, .46, 1]], [1, [.66, .9, .36, 1]]])
    # Dark gas shares a black hole's 400-particle budget and its spiral
    # steering: three open holes take 1,200 of the 2,048.
    configs['black_hole_dust'] = dict(
        configs['black_hole'], sprite='ex10_dust', max_alive=100,
        emission=dict(kind='continuous', rate_hz=50), lifetime=dict(min=1.6, max=2.2),
        initial_velocity=dict(kind='radial', speed=dict(min=60, max=200)),
        start_scale=dict(min=.16, max=.36), angular_velocity=dict(min=-1.5, max=1.5),
        scale_over_life=[[0, .5], [.3, 1], [1, .3]],
        alpha_over_life=[[0, 0], [.15, .5], [.7, .4], [1, 0]],
        color_over_life=[[0, [.1, .07, .24, 1]], [.6, [.16, .08, .3, 1]], [1, [.05, .02, .1, 1]]])
    # The fireball spell: a dense comet tail, a flame bloom on impact and the
    # ember-to-steam puff of a ball the black hole puts out.
    configs['spell_trail'] = dict(
        config('flame_glow', 56, 140, .42, 50, .5, spread=360),
        lifetime=dict(min=.18, max=.42), gravity=[0, -120], drag_per_sec=2,
        angular_velocity=dict(min=-3, max=3), color_over_life=ember_ramp,
        scale_over_life=[[0, 1], [.5, .6], [1, .1]],
        alpha_over_life=[[0, 0], [.06, 1], [.5, .7], [1, 0]])
    configs['fireball_blast'] = dict(
        config('flame_glow', 48, 48, .8, 760, 1.25, spread=360, burst=True),
        initial_velocity=dict(kind='radial', speed=dict(min=220, max=760)),
        lifetime=dict(min=.25, max=.8), start_scale=dict(min=.45, max=1.25),
        gravity=[0, -240], drag_per_sec=2.6,
        angular_velocity=dict(min=-4, max=4), color_over_life=ember_ramp,
        scale_over_life=[[0, .4], [.14, 1], [.5, .8], [1, .05]],
        alpha_over_life=[[0, 1], [.15, 1], [.55, .8], [1, 0]])
    # Fast hot fragments shoot beyond the flame bloom, arc and cool to red.
    configs['blast_embers'] = dict(
        config('spark', 64, 64, 1.1, 1250, .22, spread=360, burst=True),
        initial_velocity=dict(kind='radial', speed=dict(min=420, max=1250)),
        lifetime=dict(min=.35, max=1.1), start_scale=dict(min=.07, max=.22),
        gravity=[0, 650], drag_per_sec=1.2, angular_velocity=dict(min=-10, max=10),
        color_over_life=ember_ramp, alpha_over_life=[[0, 1], [.55, 1], [1, 0]])
    # Smoke grows behind the hot fragments and lingers after the flash.
    configs['blast_smoke'] = dict(
        config('dust', 20, 20, 1.5, 400, .85, spread=360, burst=True),
        initial_velocity=dict(kind='radial', speed=dict(min=100, max=400)),
        lifetime=dict(min=.8, max=1.5), start_scale=dict(min=.4, max=.85),
        gravity=[0, -180], drag_per_sec=2.0, angular_velocity=dict(min=-2, max=2),
        scale_over_life=[[0, .4], [.3, 1.3], [1, 2]],
        alpha_over_life=[[0, 0], [.15, .55], [.6, .4], [1, 0]],
        color_over_life=[[0, [.55, .22, .08, 1]], [.25, [.16, .12, .13, 1]],
                         [1, [.06, .055, .065, 1]]])
    configs['extinguish'] = dict(
        config('dust', 14, 14, 1.2, 110, .34, spread=140, burst=True),
        lifetime=dict(min=.7, max=1.2), start_scale=dict(min=.18, max=.34),
        gravity=[0, -90], drag_per_sec=1.6, angular_velocity=dict(min=-1.2, max=1.2),
        scale_over_life=[[0, .5], [.3, 1], [1, 1.35]],
        alpha_over_life=[[0, 0], [.08, .85], [.6, .45], [1, 0]],
        color_over_life=[[0, [1, .55, .2, 1]], [.18, [.85, .85, .9, 1]], [1, [.55, .58, .66, 1]]])
    # A hard outward dust front underneath the flames and flying embers.
    configs['blast_dust'] = dict(
        config('dust', 24, 24, .85, 1000, .7, spread=360, burst=True),
        initial_velocity=dict(kind='radial', speed=dict(min=650, max=1000)),
        lifetime=dict(min=.35, max=.85), start_scale=dict(min=.3, max=.7),
        gravity=[0, 40], drag_per_sec=2.4, angular_velocity=dict(min=-1.5, max=1.5),
        scale_over_life=[[0, .5], [.35, 1], [1, 1.5]],
        alpha_over_life=[[0, 0], [.06, .7], [.5, .4], [1, 0]],
        color_over_life=[[0, [1, .78, .5, 1]], [.25, [.62, .55, .5, 1]], [1, [.32, .3, .3, 1]]])
    # A marble the iron brick smashes: glass chips that fall away.
    configs['ball_smash'] = dict(
        config('spark', 24, 24, .65, 520, .16, spread=360, burst=True),
        initial_velocity=dict(kind='radial', speed=dict(min=150, max=520)),
        lifetime=dict(min=.25, max=.65), start_scale=dict(min=.06, max=.16),
        gravity=[0, 720], drag_per_sec=.8, angular_velocity=dict(min=-9, max=9),
        alpha_over_life=[[0, 0], [.05, 1], [.6, .85], [1, 0]],
        color_over_life=[[0, [1, 1, 1, 1]], [.5, [.8, .86, .92, 1]], [1, [.5, .55, .62, 0]]])
    # The held sprays (01 (h)): drawn as animated sprites (`effects`'
    # `SPRAY_CLIPS`, `toys::spray_look`), their particles accents along the
    # aim, each reaching 30 % further than 01 (f)'s. The cold spray: a
    # scatter of crystals along the cone and a light mist, its contact's
    # frost splashes; the fire spray: embers thrown along the cone and smoke
    # rising off its tip. A target the cone damages bursts every second
    # pulse: shards and glints, or embers, thrown off its face and falling.
    def aimed(sprite, cap, rate, life, speed, scale, spread=26, burst=False):
        return dict(sprite='ex10_' + sprite, max_alive=cap, seed=48657, blend='alpha',
                    emission=dict(kind='burst', count=rate, once=True) if burst
                    else dict(kind='continuous', rate_hz=rate),
                    lifetime=dict(min=life[0], max=life[1]),
                    initial_velocity=dict(kind='cone', direction=[1, 0], spread_deg=spread,
                                          speed=dict(min=speed[0], max=speed[1])),
                    gravity=[0, 0], drag_per_sec=.15, start_scale=dict(min=scale[0], max=scale[1]),
                    scale_over_life=[[0, .7], [.25, 1], [1, .2]],
                    alpha_over_life=[[0, 0], [.1, .8], [.65, .6], [1, 0]],
                    color_over_life=[[0, [1, 1, 1, 1]], [1, [.6, .75, .85, 1]]])
    ice_ramp = [[0, [.75, .95, 1, 1]], [.5, [.25, .65, 1, 1]], [1, [.1, .35, .8, 0]]]
    # 01 (j): the chill's flakes white and fine, fading to a pale blue.
    frost_ramp = [[0, [1, 1, 1, 1]], [.6, [.88, .96, 1, 1]], [1, [.78, .9, 1, 0]]]
    fire_ramp = [[0, [1, 1, .88, 1]], [.22, [1, .86, .38, 1]], [.5, [1, .52, .12, 1]],
                 [1, [.5, .13, .05, 0]]]
    configs['ice_beam'] = dict(
        aimed('ice_crystal', 110, 170, (.4, .65), (975, 1365), (.1, .24)),
        angular_velocity=dict(min=-8, max=8),
        scale_over_life=[[0, .5], [.18, 1], [.75, .85], [1, .15]],
        color_over_life=ice_ramp, alpha_over_life=[[0, .6], [.08, 1], [.7, .9], [1, 0]])
    configs['ice_mist'] = dict(
        aimed('flame_glow', 70, 80, (.5, .8), (780, 1100), (.45, 1.1)),
        drag_per_sec=.2, angular_velocity=dict(min=-2, max=2),
        scale_over_life=[[0, .3], [.3, 1.1], [.8, 1.8], [1, 2.2]],
        color_over_life=[[0, [.9, 1, 1, 1]], [.4, [.4, .8, 1, 1]], [1, [.2, .55, 1, 0]]],
        alpha_over_life=[[0, 0], [.12, .45], [.6, .3], [1, 0]])
    configs['frost_hit'] = dict(
        aimed('ice_crystal', 16, 12, (.22, .45), (140, 440), (.2, .4), spread=360, burst=True),
        initial_velocity=dict(kind='radial', speed=dict(min=140, max=440)),
        gravity=[0, 420], drag_per_sec=1.6, angular_velocity=dict(min=-10, max=10),
        scale_over_life=[[0, 1], [1, .3]],
        color_over_life=[[0, [1, 1, 1, 1]], [.5, [.7, .92, 1, 1]], [1, [.4, .7, 1, 0]]],
        alpha_over_life=[[0, 1], [.7, .9], [1, 0]])
    configs['flame_spray'] = dict(
        aimed('spark', 120, 200, (.28, .45), (710, 1048), (.1, .22), spread=24),
        gravity=[0, -60], drag_per_sec=.3, angular_velocity=dict(min=-6, max=6),
        scale_over_life=[[0, .6], [.2, 1], [1, .2]],
        color_over_life=fire_ramp, alpha_over_life=[[0, .7], [.1, 1], [.7, .85], [1, 0]])
    configs['flame_mist'] = dict(
        aimed('dust', 70, 70, (.6, 1.0), (420, 600), (.45, 1.0), spread=28),
        gravity=[0, -260], drag_per_sec=1.1, angular_velocity=dict(min=-2, max=2),
        scale_over_life=[[0, .4], [.4, 1.1], [1, 1.9]],
        color_over_life=[[0, [1, .8, .45, 1]], [.3, [.55, .3, .18, 1]], [1, [.16, .12, .12, 0]]],
        alpha_over_life=[[0, 0], [.15, .5], [.7, .3], [1, 0]])
    configs['flame_hit'] = dict(
        aimed('spark', 18, 14, (.2, .45), (160, 520), (.14, .3), spread=360, burst=True),
        initial_velocity=dict(kind='radial', speed=dict(min=160, max=520)),
        gravity=[0, 520], drag_per_sec=1.2, angular_velocity=dict(min=-8, max=8),
        scale_over_life=[[0, 1], [1, .25]],
        color_over_life=fire_ramp, alpha_over_life=[[0, 1], [.7, .9], [1, 0]])
    configs['ice_contact'] = dict(
        config('ice_crystal', 48, 100, .55, 190, .2, spread=360),
        initial_velocity=dict(kind='radial', speed=dict(min=55, max=190)),
        lifetime=dict(min=.25, max=.55), gravity=[0, 80], drag_per_sec=1.2,
        angular_velocity=dict(min=-6, max=6), color_over_life=ice_ramp,
        alpha_over_life=[[0, .8], [.15, 1], [.7, .8], [1, 0]])
    configs['ice_frost'] = dict(
        config('ice_crystal', 24, 24, .7, 240, .24, spread=360, burst=True),
        initial_velocity=dict(kind='radial', speed=dict(min=60, max=240)),
        lifetime=dict(min=.3, max=.7), angular_velocity=dict(min=-5, max=5),
        gravity=[0, 55], drag_per_sec=1.8, color_over_life=ice_ramp,
        alpha_over_life=[[0, 1], [.6, .8], [1, 0]])
    configs['ice_shatter'] = dict(
        configs['ice_frost'], sprite='ex10_ice_chip', max_alive=32,
        emission=dict(kind='burst', count=32, once=True),
        initial_velocity=dict(kind='radial', speed=dict(min=150, max=600)),
        gravity=[0, 600], lifetime=dict(min=.35, max=.9), start_scale=dict(min=.08, max=.25),
        angular_velocity=dict(min=-12, max=12))
    # 01 (b): the gun's flash and ricochets, the statuses' drips, flakes and
    # sparks, and the endings' bursts, all over today's sprites.
    configs['muzzle_flash'] = dict(
        config('spark', 10, 10, .12, 420, .12, direction=(1, 0), spread=50, burst=True),
        lifetime=dict(min=.06, max=.12), gravity=[0, 0], drag_per_sec=6,
        alpha_over_life=[[0, 1], [1, 0]],
        color_over_life=[[0, [1, 1, .85, 1]], [.5, [1, .7, .25, 1]], [1, [1, .35, .1, 0]]])
    configs['ricochet'] = dict(
        config('spark', 12, 12, .3, 520, .1, spread=360, burst=True),
        initial_velocity=dict(kind='radial', speed=dict(min=160, max=520)),
        lifetime=dict(min=.12, max=.3), gravity=[0, 600], drag_per_sec=1.2,
        alpha_over_life=[[0, 1], [.7, .8], [1, 0]],
        color_over_life=[[0, [1, 1, .8, 1]], [.5, [1, .75, .3, 1]], [1, [.6, .3, .1, 0]]])
    configs['steam_burst'] = dict(
        config('dust', 28, 28, 1.1, 420, .7, spread=360, burst=True),
        initial_velocity=dict(kind='radial', speed=dict(min=140, max=420)),
        lifetime=dict(min=.6, max=1.1), start_scale=dict(min=.35, max=.7),
        gravity=[0, -120], drag_per_sec=2.2, angular_velocity=dict(min=-1.5, max=1.5),
        scale_over_life=[[0, .5], [.3, 1.1], [1, 1.6]],
        alpha_over_life=[[0, 0], [.08, .8], [.6, .45], [1, 0]],
        color_over_life=[[0, [1, 1, 1, 1]], [1, [.75, .8, .88, 1]]])
    # 01 (f): bleeding drips denser, larger and a brighter maroon.
    configs['bleed_drips'] = dict(
        config('droplet', 24, 14, .8, 50, .17, direction=(0, 1), spread=50),
        gravity=[0, 480], drag_per_sec=.2, lifetime=dict(min=.45, max=.8),
        start_scale=dict(min=.1, max=.17), scale_over_life=[[0, 1], [1, .8]],
        alpha_over_life=[[0, 0], [.08, 1], [.8, .9], [1, 0]],
        color_over_life=[[0, [.8, .1, .16, 1]], [.6, [.62, .06, .12, 1]], [1, [.42, .04, .09, 0]]])
    configs['chill_flakes'] = dict(
        config('ice_crystal', 10, 6, 1.4, 30, .12, spread=180),
        gravity=[0, 40], drag_per_sec=.8, angular_velocity=dict(min=-3, max=3),
        lifetime=dict(min=.8, max=1.4), start_scale=dict(min=.06, max=.12),
        alpha_over_life=[[0, 0], [.15, .9], [.7, .7], [1, 0]], color_over_life=frost_ramp)
    # e01sfx (V30): shock's sparks over the crisp glint, white-hot at birth
    # and fading through lilac to violet, darting out and stopping short,
    # flickering on and off as they go, quicker and twice as many.
    configs['shock_sparks'] = dict(
        config('ice_glint', 24, 90, .22, 540, 1.2, spread=360),
        initial_velocity=dict(kind='radial', speed=dict(min=220, max=540)),
        lifetime=dict(min=.1, max=.22), gravity=[0, 0], drag_per_sec=7,
        angular_velocity=dict(min=-20, max=20), start_scale=dict(min=.7, max=1.2),
        scale_over_life=[[0, 1], [.5, .85], [1, .4]],
        alpha_over_life=[[0, 1], [.18, .25], [.32, 1], [.5, .2], [.64, 1], [.82, .3], [1, 0]],
        color_over_life=[[0, [1, 1, 1, 1]], [.4, [.92, .86, 1, 1]], [.7, [.7, .46, 1, 1]],
                         [1, [.46, .24, .92, 1]]])
    configs['burn_out'] = dict(
        config('dust', 16, 16, 1.4, 160, .6, spread=120, burst=True),
        lifetime=dict(min=.8, max=1.4), gravity=[0, -140], drag_per_sec=1.4,
        angular_velocity=dict(min=-1.5, max=1.5), start_scale=dict(min=.3, max=.6),
        scale_over_life=[[0, .5], [.4, 1.2], [1, 1.6]],
        alpha_over_life=[[0, 0], [.1, .75], [.6, .5], [1, 0]],
        color_over_life=[[0, [.75, .3, .1, 1]], [.25, [.2, .17, .17, 1]], [1, [.08, .07, .08, 1]]])
    configs['poof'] = dict(
        config('dust', 14, 14, .7, 220, .45, spread=360, burst=True),
        initial_velocity=dict(kind='radial', speed=dict(min=60, max=220)),
        lifetime=dict(min=.4, max=.7), gravity=[0, -40], drag_per_sec=3,
        scale_over_life=[[0, .5], [.3, 1], [1, 1.3]],
        alpha_over_life=[[0, 0], [.08, .85], [.6, .5], [1, 0]],
        color_over_life=[[0, [.88, .84, .76, 1]], [1, [.6, .58, .55, 1]]])
    configs['frost_blast'] = dict(
        configs['ice_shatter'], sprite='ex10_ice_crystal', max_alive=40,
        emission=dict(kind='burst', count=40, once=True),
        initial_velocity=dict(kind='radial', speed=dict(min=200, max=720)),
        gravity=[0, 220], lifetime=dict(min=.3, max=.8), start_scale=dict(min=.1, max=.28))
    # 01 (e): the staff light guttering out, a curl of smoke off its last
    # orange, and a crawler's puff of frost breath as it shrinks from the light.
    configs['staff_gutter'] = dict(
        config('dust', 10, 10, 1.1, 70, .32, spread=40, burst=True),
        lifetime=dict(min=.7, max=1.1), gravity=[0, -70], drag_per_sec=1.8,
        angular_velocity=dict(min=-1.2, max=1.2), start_scale=dict(min=.14, max=.32),
        scale_over_life=[[0, .4], [.3, 1], [1, 1.6]],
        alpha_over_life=[[0, 0], [.1, .7], [.6, .35], [1, 0]],
        color_over_life=[[0, [1, .7, .35, 1]], [.15, [.55, .52, .5, 1]], [1, [.3, .3, .32, 1]]])
    configs['frost_breath'] = dict(
        config('flame_glow', 12, 12, .7, 90, .5, spread=360, burst=True),
        initial_velocity=dict(kind='radial', speed=dict(min=25, max=90)),
        lifetime=dict(min=.45, max=.7), gravity=[0, -20], drag_per_sec=2.4,
        start_scale=dict(min=.25, max=.5), scale_over_life=[[0, .4], [.35, 1], [1, 1.5]],
        color_over_life=[[0, [.9, 1, 1, 1]], [.5, [.55, .85, 1, 1]], [1, [.3, .6, 1, 0]]],
        alpha_over_life=[[0, 0], [.1, .7], [.6, .4], [1, 0]])
    # 01 (c): a frozen target's glints twinkling about its cube and drifting
    # off it over the 16 px `ice_glint`, and the wisp's embers rising and
    # cooling off its trailing side over the spark.
    configs['frozen_glints'] = dict(
        config('ice_glint', 14, 9, 1.2, 30, 1.0, spread=360),
        initial_velocity=dict(kind='radial', speed=dict(min=6, max=30)),
        lifetime=dict(min=.6, max=1.2), gravity=[0, 14], drag_per_sec=1.4,
        angular_velocity=dict(min=-2, max=2), start_scale=dict(min=.4, max=1.0),
        scale_over_life=[[0, .2], [.2, 1], [.45, .45], [.7, 1], [1, 0]],
        alpha_over_life=[[0, 0], [.1, 1], [.35, .35], [.6, 1], [1, 0]],
        color_over_life=[[0, [1, 1, 1, 1]], [1, [.72, .9, 1, 1]]])
    configs['wisp_embers'] = dict(
        configs['torch_embers'], max_alive=24, emission=dict(kind='continuous', rate_hz=14),
        initial_velocity=dict(kind='cone', direction=[-.3, -1], spread_deg=50,
                              speed=dict(min=20, max=75)),
        gravity=[0, -90], lifetime=dict(min=.4, max=1.2), start_scale=dict(min=.04, max=.15))
    # The quick fixes: an orb taken, a ring of sparks in its own colour that
    # rise and fade, with a few glints among them.
    for kind, ramp in (('health', [[0, [1, .78, .74, 1]], [.3, [1, .3, .28, 1]], [1, [.55, .06, .1, 0]]]),
                       ('mana', [[0, [.85, .92, 1, 1]], [.3, [.4, .55, 1, 1]], [1, [.18, .14, .62, 0]]])):
        configs[f'orb_{kind}'] = dict(
            config('spark', 26, 26, .75, 190, .3, spread=360, burst=True),
            initial_velocity=dict(kind='radial', speed=dict(min=70, max=190)),
            lifetime=dict(min=.45, max=.75), gravity=[0, -60], drag_per_sec=2.2,
            start_scale=dict(min=.14, max=.3), scale_over_life=[[0, .6], [.2, 1], [1, .1]],
            alpha_over_life=[[0, 0], [.08, 1], [.6, .7], [1, 0]], color_over_life=ramp)
    # 01 (f): a blow's blood and a bleed's first spurt, the splat of what
    # iron kills, a burning target's embers, the push's warp in the gravity
    # purple (palette `Ж`–`Щ`), a strike's sparks, a thaw's glints, iron's
    # hard landing and a refused spell's fizzle.
    blood = [[0, [.96, .2, .22, 1]], [.3, [.78, .08, .13, 1]], [1, [.42, .03, .08, 0]]]
    configs['blood_burst'] = dict(
        config('droplet', 18, 18, .6, 420, .24, spread=150, burst=True),
        lifetime=dict(min=.32, max=.6), gravity=[0, 1100], drag_per_sec=1.1,
        start_scale=dict(min=.12, max=.24), scale_over_life=[[0, 1], [.7, .85], [1, .5]],
        alpha_over_life=[[0, 1], [.7, .95], [1, 0]], color_over_life=blood)
    configs['blood_spurt'] = dict(
        config('droplet', 12, 12, .7, 380, .2, spread=40, burst=True),
        lifetime=dict(min=.4, max=.7), gravity=[0, 1000], drag_per_sec=.8,
        start_scale=dict(min=.1, max=.2), scale_over_life=[[0, 1], [.7, .85], [1, .5]],
        alpha_over_life=[[0, 1], [.7, .95], [1, 0]], color_over_life=blood)
    configs['gore_burst'] = dict(
        config('droplet', 56, 56, .9, 760, .4, spread=360, burst=True),
        initial_velocity=dict(kind='radial', speed=dict(min=180, max=760)),
        lifetime=dict(min=.45, max=.9), gravity=[0, 1300], drag_per_sec=1.4,
        start_scale=dict(min=.16, max=.4), scale_over_life=[[0, .8], [.15, 1], [1, .6]],
        alpha_over_life=[[0, 1], [.75, .95], [1, 0]],
        color_over_life=[[0, [.9, .14, .18, 1]], [.25, [.64, .05, .1, 1]], [1, [.26, .02, .05, 0]]])
    configs['burn_embers'] = dict(
        configs['torch_embers'], max_alive=24, emission=dict(kind='continuous', rate_hz=24),
        initial_velocity=dict(kind='cone', direction=[0, -1], spread_deg=70,
                              speed=dict(min=30, max=110)),
        gravity=[0, -120], lifetime=dict(min=.35, max=1.0), start_scale=dict(min=.06, max=.2))
    configs['strike_sparks'] = dict(
        config('spark', 32, 32, .5, 650, .2, spread=150, burst=True),
        lifetime=dict(min=.18, max=.5), gravity=[0, 1200], drag_per_sec=1.0,
        angular_velocity=dict(min=-12, max=12), start_scale=dict(min=.08, max=.2),
        alpha_over_life=[[0, 1], [.6, .9], [1, 0]],
        color_over_life=[[0, [1, 1, 1, 1]], [.25, [.85, .75, 1, 1]], [.6, [.62, .42, 1, 1]],
                         [1, [.36, .2, .75, 0]]])
    configs['thaw_glints'] = dict(
        config('ice_glint', 16, 16, .9, 160, .9, spread=360, burst=True),
        initial_velocity=dict(kind='radial', speed=dict(min=40, max=160)),
        lifetime=dict(min=.45, max=.9), gravity=[0, 260], drag_per_sec=1.6,
        angular_velocity=dict(min=-3, max=3), start_scale=dict(min=.45, max=.9),
        scale_over_life=[[0, 1], [.5, .7], [1, 0]], alpha_over_life=[[0, 1], [.6, .8], [1, 0]],
        color_over_life=[[0, [1, 1, 1, 1]], [.5, [.75, .93, 1, 1]], [1, [.45, .75, 1, 1]]])
    configs['iron_dust'] = dict(
        config('dust', 22, 22, .9, 420, .62, spread=170, burst=True),
        lifetime=dict(min=.5, max=.9), gravity=[0, 60], drag_per_sec=3.0,
        angular_velocity=dict(min=-1.5, max=1.5), start_scale=dict(min=.3, max=.62),
        scale_over_life=[[0, .45], [.3, 1], [1, 1.45]],
        alpha_over_life=[[0, 0], [.06, .8], [.55, .45], [1, 0]],
        color_over_life=[[0, [.78, .7, .6, 1]], [.4, [.55, .5, .46, 1]], [1, [.32, .3, .3, 1]]])
    configs['fizzle'] = dict(
        config('spark', 16, 16, .45, 140, .16, spread=360, burst=True),
        initial_velocity=dict(kind='radial', speed=dict(min=30, max=140)),
        lifetime=dict(min=.25, max=.45), gravity=[0, 220], drag_per_sec=3.2,
        angular_velocity=dict(min=-8, max=8), start_scale=dict(min=.07, max=.16),
        alpha_over_life=[[0, .9], [.3, 1], [.5, .3], [.7, .9], [1, 0]],
        color_over_life=[[0, [.92, .86, 1, 1]], [.4, [.6, .55, .7, 1]], [1, [.3, .28, .34, 0]]])
    # 01 (g): a lit fuse's sparks and smoke, a crate catching fire and
    # falling in, a keg's staves flung out over the missile's four bursts,
    # and a rock breaking where it lands.
    def full(sprite, cap, emission, life, velocity, gravity, drag, scale, size, alpha, color, spin=(0, 0)):
        return dict(sprite='ex10_' + sprite, max_alive=cap, seed=48657, blend='alpha', emission=emission,
                    lifetime=dict(min=life[0], max=life[1]), initial_velocity=velocity, gravity=list(gravity),
                    drag_per_sec=drag, start_scale=dict(min=scale[0], max=scale[1]), scale_over_life=size,
                    alpha_over_life=alpha, color_over_life=color, angular_velocity=dict(min=spin[0], max=spin[1]))
    def burst(count):
        return dict(kind='burst', count=count, once=True)
    def cone(direction, spread, low, high):
        return dict(kind='cone', direction=list(direction), spread_deg=spread, speed=dict(min=low, max=high))
    # 01 (j): the frost's flakes by its stage, a pulse every 0.45 s of one,
    # one, two and three crystals, each emitter its target's own.
    for stage, (count, cap) in enumerate(((1, 3), (1, 4), (2, 7), (3, 10)), start=1):
        configs[f'chill_flakes_{stage}'] = full(
            'ice_crystal', cap, dict(kind='pulse', count_per_pulse=count, interval_sec=.45), (.8, 1.3),
            cone((0, -1), 180, 10, 24 + 4 * stage), (0, 36), .8, (.05, .08 + .01 * stage),
            [[0, .7], [.25, 1], [1, .2]], [[0, 0], [.15, .75], [.7, .55], [1, 0]], frost_ramp, (-3, 3))
    # 01 (j): a hole's opening, sparks set on a ring about it that rush in
    # to the core over its 0.3 s (`hole_particles` places and steers them).
    configs['hole_open'] = full(
        'spark', 72, burst(72), (.32, .4), dict(kind='radial', speed=dict(min=360, max=520)), (0, 0), 0,
        (.08, .22), [[0, .6], [.5, 1], [1, .3]], [[0, 0], [.1, 1], [.8, .9], [1, 0]],
        [[0, [.85, .75, 1, 1]], [.5, [.96, .55, .98, 1]], [1, [1, .92, .8, 1]]], (3, 10))
    # 01 (j): the force push's wave kicks grit up where it scrapes a floor,
    # accents to its dust's clip; thrown up in a cone, so it needs no turn
    # for a left aim.
    configs['push_grit'] = full(
        'dust', 16, burst(6), (.25, .5), cone((0, -1), 110, 140, 360), (0, 900), 2.0, (.05, .12),
        [[0, 1], [1, .5]], [[0, .9], [.7, .6], [1, 0]],
        [[0, [.66, .6, .52, 1]], [1, [.4, .36, .32, 0]]], (-3, 3))
    configs['fuse_sparks'] = full(
        'spark', 18, dict(kind='continuous', rate_hz=48), (.16, .4), cone((0, -1), 200, 50, 170), (0, 420), .6,
        (.05, .12), [[0, 1], [1, .3]], [[0, 1], [.7, .9], [1, 0]],
        [[0, [1, 1, .86, 1]], [.3, [1, .86, .32, 1]], [.7, [1, .42, .1, 1]], [1, [.5, .1, .05, 0]]])
    configs['fuse_smoke'] = full(
        'dust', 8, dict(kind='continuous', rate_hz=7), (.6, 1.0), cone((0, -1), 35, 15, 40), (0, -30), 1.2,
        (.08, .14), [[0, .6], [1, 1.6]], [[0, 0], [.2, .35], [1, 0]],
        [[0, [.62, .6, .58, 1]], [1, [.34, .33, .34, 1]]], (-1, 1))
    configs['crate_ignite'] = full(
        'flame_glow', 14, burst(14), (.25, .55), cone((0, -1), 140, 60, 210), (0, -220), 1.4, (.22, .48),
        [[0, .5], [.2, 1], [1, .1]], [[0, 0], [.08, 1], [.6, .7], [1, 0]], ember_ramp, (-3, 3))
    configs['crate_collapse'] = full(
        'char_splinter', 20, burst(20), (.55, 1.05), cone((0, -1), 220, 140, 420), (0, 620), .7, (.26, .42),
        [[0, 1], [1, .85]], [[0, 1], [.75, .9], [1, 0]], [[0, [1, 1, 1, 1]], [1, [.55, .5, .48, 1]]], (-12, 12))
    configs['collapse_embers'] = full(
        'spark', 26, burst(26), (.5, 1.2), cone((0, -1), 150, 60, 280), (0, -60), 1.1, (.06, .16),
        [[0, 1], [1, .3]], [[0, 1], [.7, .85], [1, 0]], ember_ramp, (-6, 6))
    configs['keg_staves'] = full(
        'keg_stave', 10, burst(10), (.5, 1.0), dict(kind='radial', speed=dict(min=260, max=720)), (0, 700), .9,
        (.2, .32), [[0, 1], [1, .9]], [[0, 1], [.8, .9], [1, 0]], [[0, [1, 1, 1, 1]], [1, [.6, .55, .52, 1]]],
        (-14, 14))
    # 01 (h): the title's stars, twinkling over its night sky, and a shooting
    # star's streak. 01 (i): three sizes, the small ones cool and the large
    # ones warm; each star alone at its point, one twinkle at a time over a
    # slow lifetime of its own, so no two keep time.
    for size, scale, life, color in (
        ('small', (.45, .75), (5.6, 10.8), [[0, [.84, .9, 1, 1]], [1, [.72, .8, 1, 1]]]),
        ('medium', (.9, 1.35), (6.4, 12.0), [[0, [1, 1, 1, 1]], [1, [.86, .82, 1, 1]]]),
        ('large', (1.7, 2.3), (8.0, 14.0), [[0, [1, .96, .88, 1]], [1, [.92, .88, 1, 1]]]),
    ):
        configs[f'title_twinkle_{size}'] = full(
            'title_star', 1, dict(kind='continuous', rate_hz=1.5), life, cone((0, -1), 360, 0, 1), (0, 0), 1.0,
            scale, [[0, .55], [.5, 1], [1, .55]], [[0, 0], [.4, 1], [.6, 1], [1, 0]], color)
    configs['title_meteor'] = full(
        'title_star', 140, dict(kind='continuous', rate_hz=220), (.25, .5), cone((0, -1), 360, 0, 18), (0, 0), 1.0,
        (.7, 1.3), [[0, 1], [1, .15]], [[0, 1], [1, 0]], [[0, [1, 1, 1, 1]], [1, [.7, .78, 1, 1]]])
    configs['rock_chips'] = full(
        'rock_chip', 8, burst(8), (.3, .6), cone((0, -1), 160, 90, 260), (0, 650), .5, (.14, .24),
        [[0, 1], [1, .8]], [[0, 1], [.7, .9], [1, 0]], [[0, [1, 1, 1, 1]], [1, [.7, .7, .7, 1]]], (-10, 10))
    # 01 (k): the lava's freeze and thaw, each burst over within a second so
    # a basin's bursts stay under the cap: frost mist off its surface as the
    # freeze's front comes down, cold glints as it starts, sparks from its
    # cracks and spatter as it melts.
    configs['lava_mist'] = full(
        'dust', 24, burst(3), (.6, 1.0), cone((0, -1), 80, 10, 35), (0, -25), 1.8, (.3, .45),
        [[0, .7], [.5, 1.3], [1, 1.9]], [[0, 0], [.25, .09], [.7, .06], [1, 0]],
        [[0, [.9, .96, 1, 1]], [1, [.75, .85, .95, 0]]])
    configs['lava_frost'] = full(
        'ice_crystal', 24, burst(4), (.5, .9), cone((0, -1), 70, 30, 90), (0, -20), 1.2, (.05, .1),
        [[0, 1], [1, .6]], [[0, 0], [.15, .9], [.7, .6], [1, 0]],
        [[0, [1, 1, 1, 1]], [1, [.8, .92, 1, 0]]], (-3, 3))
    configs['lava_sparks'] = full(
        'spark', 24, burst(7), (.25, .6), cone((0, -1), 50, 140, 330), (0, 900), .4, (.06, .13),
        [[0, 1], [1, .4]], [[0, 1], [.6, .9], [1, 0]],
        [[0, [1, 1, .86, 1]], [.25, [1, .86, .32, 1]], [.65, [1, .42, .1, 1]], [1, [.5, .1, .05, 0]]])
    configs['lava_spatter'] = full(
        'droplet', 32, burst(6), (.35, .7), cone((0, -1), 60, 160, 380), (0, 1500), .2, (.12, .22),
        [[0, 1], [1, .7]], [[0, 1], [.75, 1], [1, 0]],
        [[0, [1, .95, .6, 1]], [.3, [1, .62, .2, 1]], [.8, [.85, .22, .1, 1]], [1, [.4, .08, .06, 0]]])
    # e01tomes: each book's motes in its colour, at most 8 alive off its
    # centre: the pact's embers rising and cooling to ash, bounding's small
    # blue sparks rising, arcane's violet sparks drifting out and twinkling;
    # each take's sparks following it out; and the bound's sparks ringing
    # out from its ring and the motes it leaves as the wizard rises. Particles
    # draw under the book, so its motes leave it fast and then drift.
    twinkle = [[0, 0], [.12, 1], [.35, .45], [.55, 1], [.8, .6], [1, 0]]
    configs['tome_pact_motes'] = full(
        'mote', 8, dict(kind='continuous', rate_hz=6), (.9, 1.3), cone((0, -1), 160, 40, 75), (0, -30), 2.2,
        (.3, .45), [[0, .6], [.2, 1], [1, .5]], [[0, 0], [.1, 1], [.7, .8], [1, 0]],
        [[0, [1, .9, .55, 1]], [.35, [1, .52, .16, 1]], [.7, [.75, .3, .14, 1]], [1, [.4, .36, .36, 1]]])
    configs['tome_bounding_motes'] = full(
        'title_star', 8, dict(kind='continuous', rate_hz=6), (.8, 1.3), cone((0, -1), 130, 45, 80), (0, -40), 2.0,
        (.7, 1.1), [[0, .5], [.25, 1], [1, .3]], twinkle,
        [[0, [.88, .97, 1, 1]], [.5, [.52, .82, 1, 1]], [1, [.3, .62, 1, 0]]], (-2, 2))
    configs['tome_arcane_motes'] = full(
        'title_star', 8, dict(kind='continuous', rate_hz=5), (1.0, 1.6), dict(kind='radial', speed=dict(min=40, max=70)),
        (0, -12), 2.4, (.7, 1.1), [[0, .5], [.25, 1], [1, .3]], twinkle,
        [[0, [.97, .93, 1, 1]], [.4, [.76, .52, 1, 1]], [1, [.5, .26, .92, 0]]], (-3, 3))
    for kind, sprite, color in (
        ('pact', 'mote', [[0, [1, .96, .8, 1]], [.25, [1, .7, .28, 1]], [.6, [.95, .32, .1, 1]], [1, [.4, .16, .1, 0]]]),
        ('bounding', 'title_star', [[0, [1, 1, 1, 1]], [.3, [.68, .9, 1, 1]], [1, [.3, .62, 1, 0]]]),
        ('arcane', 'title_star', [[0, [1, 1, 1, 1]], [.3, [.86, .7, 1, 1]], [1, [.52, .26, .95, 0]]]),
    ):
        configs[f'tome_{kind}_take_sparks'] = full(
            sprite, 24, burst(24), (.45, .9), dict(kind='radial', speed=dict(min=70, max=240)), (0, -70), 2.0,
            (.9, 1.4) if sprite == 'title_star' else (.35, .55), [[0, 1], [.5, .8], [1, .2]],
            [[0, 1], [.7, .85], [1, 0]], color, (-4, 4))
    sky = [[0, [1, 1, 1, 1]], [.3, [.72, .92, 1, 1]], [1, [.32, .64, 1, 0]]]
    configs['bound_sparks'] = full(
        'title_star', 20, burst(20), (.25, .5), dict(kind='radial', speed=dict(min=160, max=340)), (0, 260), 2.6,
        (.7, 1.1), [[0, 1], [1, .3]], [[0, 1], [.6, .9], [1, 0]], sky, (-6, 6))
    configs['bound_trail'] = full(
        'mote', 12, burst(12), (.4, .75), dict(kind='radial', speed=dict(min=6, max=34)), (0, 40), 1.4,
        (.3, .45), [[0, 1], [1, .4]], [[0, 0], [.1, 1], [.6, .7], [1, 0]], sky)
    # e01foes: the beetle's paw dust, kicked up from its raking foot every
    # 0.15 s of its tell and drifting back, earth-brown, the clods its frames
    # throw; the goblin's dash, a scuff of dust off its heels skidding out
    # low along the ground; the snowball's burst, chips of packed snow flung
    # out and falling with a few flakes, white. Particles draw under the
    # sprites, so each launches clear of the body or the burst first.
    earth = [[0, [.62, .5, .38, 1]], [.6, [.5, .42, .34, 1]], [1, [.38, .33, .29, 0]]]
    # A pulse of four every 0.15 s while it paws, its longest puff
    # overlapping four pulses.
    configs['paw_dust'] = full(
        'dust', 16, dict(kind='pulse', count_per_pulse=4, interval_sec=.15), (.35, .6), cone((0, -1), 120, 50, 120), (0, 160), 2.2, (.18, .32),
        [[0, .6], [.3, 1], [1, 1.4]], [[0, 0], [.12, .85], [.6, .6], [1, 0]], earth, (-2, 2))
    configs['dash_dust'] = full(
        'dust', 10, burst(8), (.3, .55), cone((0, -1), 170, 60, 170), (0, 220), 3.0, (.2, .34),
        [[0, .5], [.3, 1], [1, 1.5]], [[0, 0], [.1, .8], [.55, .55], [1, 0]],
        [[0, [.7, .66, .6, 1]], [1, [.45, .43, .4, 0]]], (-2, 2))
    configs['snowball_burst'] = full(
        'ice_chip', 16, burst(16), (.35, .75), dict(kind='radial', speed=dict(min=110, max=260)), (0, 520), 1.4,
        (.12, .26), [[0, 1], [1, .6]], [[0, 1], [.7, .9], [1, 0]],
        [[0, [1, 1, 1, 1]], [.5, [.86, .94, 1, 1]], [1, [.7, .84, .96, 0]]], (-10, 10))
    # e01sfx (V27): a strike on the ground, its sparks bursting low and wide
    # along it over the white star, a few rising, white to violet; heavy
    # gravity flattens their hops and they fade as they come down.
    configs['ground_sparks'] = full(
        'title_star', 32, burst(32), (.18, .4), cone((0, -1), 176, 240, 700), (0, 2400), 1.4, (.6, 1.2),
        [[0, 1], [.6, .75], [1, .3]], [[0, 1], [.4, .95], [.75, .3], [1, 0]],
        [[0, [1, 1, 1, 1]], [.2, [.92, .86, 1, 1]], [.55, [.68, .46, 1, 1]], [1, [.42, .22, .88, 1]]], (-10, 10))
    # e01sfx (V33): a crate breaking, splinters of its fresh pale pine flung
    # up and out over the faceted chip, which turns their faces light to
    # dark as they spin, browning as they fall.
    configs['plank_splinters'] = full(
        'ice_chip', 20, burst(20), (.45, .9), cone((0, -1), 200, 160, 480), (0, 900), .8, (.09, .19),
        [[0, 1], [1, .85]], [[0, 1], [.75, .9], [1, 0]],
        [[0, [.93, .74, .47, 1]], [.6, [.86, .66, .4, 1]], [1, [.58, .42, .27, 1]]], (-14, 14))
    # e01sfx (V37): the sprays on stone, wood and whatever else is not alive,
    # each bit thrown up and out small and bright, then slowing and
    # swelling. The frost's chips white and fast over the soft glow, its
    # steam pale blue and faint, as subtle as the chill's frost; the fire's
    # sparks white-hot to orange over the puff, its soot a dark puff that
    # hangs on the stone and fades.
    configs['frost_wall_hit'] = full(
        'flame_glow', 14, burst(10), (.35, .7), cone((0, -1), 220, 90, 300), (0, -40), 5.0,
        (.12, .22), [[0, .4], [.25, 1], [1, 2.6]], [[0, 1], [.2, .75], [.6, .35], [1, 0]],
        [[0, [1, 1, 1, 1]], [.3, [.9, .96, 1, 1]], [1, [.74, .86, 1, 1]]], (-2, 2))
    configs['flame_wall_hit'] = full(
        'dust', 16, burst(11), (.55, .95), cone((0, -1), 220, 160, 520), (0, -50), 4.6,
        (.08, .15), [[0, .7], [.3, .9], [1, 3.6]], [[0, 1], [.3, .9], [.65, .42], [1, 0]],
        [[0, [1, 1, .85, 1]], [.22, [1, .72, .28, 1]], [.38, [.5, .28, .16, 1]], [.55, [.14, .12, .11, 1]],
         [1, [.09, .08, .08, 1]]], (-3, 3))
    # e01hollow's geyser: embers spat from its mouth while it sputters and
    # erupts, thrown high, arcing out and falling back as they cool; at an
    # eruption's start a burst of them flung up and out of the plume, fast
    # enough to clear it within a fifth of a second.
    geyser_ramp = [[0, [1, 1, .9, 1]], [.25, [1, .84, .36, 1]], [.6, [1, .45, .1, 1]],
                   [.85, [.6, .12, .05, 1]], [1, [.25, .05, .04, 0]]]
    configs['geyser_embers'] = dict(
        config('spark', 16, 18, 1.3, 330, .2, spread=50),
        initial_velocity=dict(kind='cone', direction=[0, -1], spread_deg=50, speed=dict(min=150, max=330)),
        lifetime=dict(min=.6, max=1.3), start_scale=dict(min=.07, max=.2), gravity=[0, 420], drag_per_sec=.5,
        angular_velocity=dict(min=-6, max=6), color_over_life=geyser_ramp,
        scale_over_life=[[0, .8], [.2, 1], [1, .3]], alpha_over_life=[[0, 0], [.05, 1], [.7, .9], [1, 0]])
    configs['geyser_burst'] = dict(
        config('spark', 24, 24, 1.1, 620, .24, spread=110, burst=True),
        initial_velocity=dict(kind='cone', direction=[0, -1], spread_deg=110, speed=dict(min=260, max=620)),
        lifetime=dict(min=.5, max=1.1), start_scale=dict(min=.08, max=.24), gravity=[0, 700], drag_per_sec=1.1,
        angular_velocity=dict(min=-9, max=9), color_over_life=geyser_ramp,
        scale_over_life=[[0, 1], [.5, .7], [1, .2]], alpha_over_life=[[0, 1], [.6, .95], [1, 0]])
    # e01flask: the flask's splash, drops flung out past the burst's ring to
    # the splash's reach and falling, bright first; poison's bubbles welling
    # off a body, launched fast enough to clear it, then drifting up as they
    # swell and pop; Corroded's sparse fizz, white glints darting off the
    # plates; its burst as it takes, drops of the molten melt spat up and
    # falling, white-hot green flashing violet as they cool.
    toxic = [[0, [.9, 1, .62, 1]], [.35, [.6, .9, .3, 1]], [1, [.3, .6, .12, 0]]]
    configs['flask_splash'] = full(
        'droplet', 28, burst(28), (.4, .75), dict(kind='radial', speed=dict(min=160, max=380)), (0, 760), 1.5,
        (.1, .2), [[0, 1], [.6, .9], [1, .6]], [[0, 1], [.7, .9], [1, 0]], toxic, (-6, 6))
    configs['poison_bubbles'] = full(
        'mote', 14, dict(kind='continuous', rate_hz=7), (.9, 1.4), cone((0, -1), 70, 70, 140), (0, -30), 2.0,
        (.14, .22), [[0, .55], [.7, 1], [.9, 1.25], [1, .4]], [[0, 0], [.1, .95], [.85, .8], [1, 0]],
        [[0, [.8, 1, .55, 1]], [.6, [.55, .88, .28, 1]], [1, [.4, .75, .2, 0]]])
    verdigris = [[0, [.78, .95, .86, 1]], [.5, [.48, .74, .62, 1]], [1, [.3, .5, .42, 0]]]
    configs['corrode_fizz'] = full(
        'ice_glint', 8, dict(kind='continuous', rate_hz=5), (.25, .5), dict(kind='radial', speed=dict(min=70, max=140)),
        (0, -40), 4.5, (.28, .45), [[0, .6], [.3, 1], [1, .3]], [[0, 0], [.1, 1], [.6, .8], [1, 0]], verdigris, (-4, 4))
    configs['corrode_burst'] = full(
        'droplet', 22, burst(22), (.5, .9), cone((0, -1), 210, 150, 360), (0, 1000), 1.1, (.1, .19),
        [[0, 1], [.5, .9], [1, .6]], [[0, 1], [.75, .95], [1, 0]],
        [[0, [.92, 1, .7, 1]], [.25, [.62, .92, .3, 1]], [.6, [.66, .5, 1, 1]], [1, [.3, .55, .15, 0]]], (-6, 6))
    return configs


SHADERS=('soft_glow',)
# Soft-glow uniforms: falloff exponent, hot-core boost, dither steps, peak alpha.
MATERIALS={'soft_halo':('soft_glow',[1.8,0.0,1.0,0.1]),'soft_flame':('soft_glow',[2.2,0.35,1.0,0.6])}


def mirror_facing(images,lit,animations):
    """Left-facing copies of the wizard's frames and clips, the fireball's, the
    fire missile's, the enemies' and the beetle's charge streaks: nothing flips
    a sprite in place, so the kit's animator, and 01's fireballs, missiles and
    enemies, show mirrored art by facing. Their maps derive from the mirrored
    silhouettes. After the builders, `effects.build_foe_art` making the
    streaks' clip."""
    from PIL import ImageOps
    from actors import ENEMY_CLIPS
    from effects import FACING_CLIPS
    flying=('fireball','fire_missile')
    for clip in sorted(c for c in animations if c.startswith('player') or c in flying or c in ENEMY_CLIPS or c in FACING_CLIPS):
        frames=[]
        for frame in animations[clip]['frames']:
            name=frame['sprite'].removeprefix('ex10_');left=name+'_left'
            images[left]=ImageOps.mirror(images[name])
            if name in lit:lit.add(left)
            frames.append(dict(frame,sprite='ex10_'+left))
        animations[clip+'_left']=dict(animations[clip],frames=frames)


def mirror_anchors(anchors,images):
    """Each left-facing wizard frame's staff light anchor: its right-facing
    twin's mirrored about the frame's middle, x 48, as its art is."""
    from actors import WIZARD
    for name,(x,y) in list(anchors.items()):
        if name+'_left' in images:anchors[name+'_left']=[round(WIZARD-x,3),y]


def check_ice_fits(images):
    """Each cube's cracked twin, which a thaw flickers to, covers what the
    whole one does. Each kind's cube is fitted to its hurtbox's box
    (`effects.HURTBOXES`), which its body file's hurtbox is made from and
    its prefabs are held to (`check_bodies`), so a hurtbox the run tunes
    cannot leave its ice behind."""
    from art import STATUS_CLASSES
    from effects import HURTBOXES
    for name in [*HURTBOXES,*STATUS_CLASSES]:
        whole,cracked=images[f'status_ice_{name}'],images[f'status_ice_{name}_cracked']
        if cracked.size!=whole.size or cracked.getbbox()!=whole.getbbox():
            raise ValueError(f'status_ice_{name}_cracked: covers {cracked.getbbox()}, not its cube\'s {whole.getbbox()}')


# The prefabs each actor's body file holds (`check_bodies`): its own, and the
# armoured troll's, drawn on the troll's rig.
BODY_PREFABS={'troll':('troll','troll_armoured')}


def bodies():
    """Each actor's `bodies` data by name, from `actors.BODIES` and
    `effects.HURTBOXES`: its frame, its body's centre and half size, its
    hurtbox as a prefab writes one, and its points facing right and left,
    the left mirrored about the body's centre, where 01 draws a left-facing
    frame's body (as `mirror_anchors` mirrors the wizard's, whose body is his
    frame's middle). A walker's body and the wizard's end on their frames'
    feet row."""
    from actors import BODIES
    from art import PLAYER_FEET, WALKER_FEET
    from effects import HURTBOXES
    feet={'player':PLAYER_FEET,**{prefix.split('_')[0]:row for prefix,row in WALKER_FEET.items()}}
    made={}
    for actor,body in BODIES.items():
        (cx,cy),(hx,hy)=body['centre'],body['half']
        if actor in feet and cy+hy!=feet[actor]:raise ValueError(f"{actor}: its body ends on row {cy+hy}, its frames' feet on {feet[actor]}")
        offset,half=[cx,cy],[hx,hy]
        if actor in HURTBOXES:
            x0,y0,x1,y1=HURTBOXES[actor];offset,half=[whole((x0+x1)/2),whole((y0+y1)/2)],[whole((x1-x0)/2),whole((y1-y0)/2)]
        if body.get('hurtbox')=='circle' and half[0]!=half[1]:raise ValueError(f'{actor}: a circle hurtbox needs a square box, not {half}')
        shape=dict(circle=half[0]) if body.get('hurtbox')=='circle' else dict(aabb=half)
        points={name:dict(right=[x,y],left=[2*cx-x,y]) for name,(x,y) in body.get('points',{}).items()}
        made[actor]=dict(frame=list(body['frame']),centre=[cx,cy],half=[hx,hy],hurtbox=dict(offset=offset,shape=shape),points=points)
    return made


def whole(value):
    """`value` as an int when it is one, as the prefabs write it."""
    return int(value) if value==int(value) else value


def check_bodies(made):
    """Each actor's prefabs (`BODY_PREFABS`) hold its body (`bodies`): the
    rigid body's box and offset, the hurtbox, and an aim's origin at its
    centre, so a prefab off its actor's body file fails the run."""
    for actor,body in made.items():
        for name in BODY_PREFABS.get(actor,(actor,)):
            components=json.loads((CONTENT/'prefabs'/f'{name}.json').read_text())['components']
            rigid=components['rigid_body']
            held={'rigid body':[rigid['shape'],rigid.get('offset',[0,0])],'hurtbox':components['hurtbox']}
            wanted={'rigid body':[dict(kind='aabb',half_extents=body['half']),body['centre']],'hurtbox':body['hurtbox']}
            if 'aim' in components:held['aim']=components['aim'].get('offset',[0,0]);wanted['aim']=body['centre']
            for part,value in held.items():
                if value!=wanted[part]:
                    raise ValueError(f"prefabs/{name}.json: its {part} {value} is not its body's {wanted[part]} (data/bodies/{actor}.json)")


def check_frost_fits(images):
    """Each frost sprite keeps to its box, its kind's fitted box or its
    class's status box, grown by `effects.FROST_REACH` for its crust's
    spikes, as `check_ice_fits` holds the cubes to their hurtboxes."""
    from art import STATUS_CLASSES
    from effects import FROST_KINDS, FROST_REACH, FROST_STAGES, fitted_box, status_box
    boxes={**{kind:fitted_box(kind) for kind in FROST_KINDS},**{name:status_box(size) for name,size in STATUS_CLASSES.items()}}
    for name,(x0,y0,x1,y1) in boxes.items():
        for stage in range(1,FROST_STAGES+1):
            bbox=images[f'frost_{name}_{stage}'].getbbox()
            if bbox is None:raise ValueError(f'frost_{name}_{stage}: empty')
            left,top,right,bottom=bbox
            if left<x0-FROST_REACH or top<y0-FROST_REACH or right-1>x1+FROST_REACH or bottom-1>y1+FROST_REACH:
                raise ValueError(f'frost_{name}_{stage}: reaches {bbox}, past its box {(x0,y0,x1,y1)} by more than {FROST_REACH}')


def write_json(path,data):
    path.parent.mkdir(parents=True,exist_ok=True)
    path.write_bytes(json_bytes(data))


def json_bytes(data):
    return (json.dumps(data,indent=2,sort_keys=True)+'\n').encode()


def png(im):
    out=io.BytesIO();im.save(out,format='PNG',compress_level=9,optimize=False);return out.getvalue()


class Made:
    """What one family makes: its sprites, lit names and clips, the
    wizard's anchors, the level's prepared source and what it read, the
    particle configs, then every file by path and its manifest entries by
    place (`entries_of`)."""

    def __init__(self):
        self.images,self.lit,self.animations,self.anchors={},set(),{},{}
        self.source,self.read,self.configs,self.files,self.entries=None,set(),{},{},{}


class Watched(dict):
    """Sprites by name that record the names read from and written to them."""

    def __init__(self,*args):
        super().__init__(*args);self.read,self.written=set(),set()

    def __getitem__(self,name):
        self.read.add(name);return super().__getitem__(name)

    def __setitem__(self,name,im):
        self.written.add(name);super().__setitem__(name,im)


def art(family):
    """Art family `family`'s builder: its drawing (`art.art_families`), then
    its left-facing twins and the staff light's anchors."""
    def build(made,stage):
        made.anchors=art_families()[family](made.images,made.lit,made.animations) or {}
        mirror_facing(made.images,made.lit,made.animations);mirror_anchors(made.anchors,made.images)
    return build


def level_family(made,stage):
    """The map, its tileset record, opaque tiles and prefabs, and the
    moving platforms' decks it draws from the deck tile, all from the
    stage's sprites, every family's, and its tileset record."""
    sprites,lit,_=stage.kept()
    watched=Watched(sprites);tiled,source,prefabs=build_level(watched,lit,tileset=stage.path('tools/tileset.json'))
    made.images={name:dict.__getitem__(watched,name) for name in watched.written}
    made.lit={name for name in made.images if name in lit}
    made.files['assets/tilemaps/level.tmj']=tiled_text(tiled).encode()
    made.entries[('tilemaps','ex10_level')]=dict(path='tilemaps/level.tmj')
    # The map's tile IDs, read back by the next build, so `tungsten asset
    # build --check` fails on a tileset change.
    made.files['tools/tileset.json']=json_bytes(source['tileset'])
    path='data/opaque_tiles/level.json'
    made.files['assets/'+path]=json_bytes(opaque_tiles(watched,tiled))
    made.entries[('data','opaque_tiles','level')]=dict(path=path)
    # The prefabs the map's object layers name, one per class.
    for name,prefab in sorted(prefabs.items()):
        path=f'prefabs/{name}.json';made.files['assets/'+path]=json_bytes(prefab)
        made.entries[('prefabs',name)]=dict(path=path)
    made.source=source
    made.read=watched.read|{s.removeprefix('ex10_') for s in strings(tiled,prefabs,source['props']) if s.startswith('ex10_')}


def strings(*data):
    """Every string inside `data`."""
    for item in data:
        if isinstance(item,str):yield item
        elif isinstance(item,dict):yield from strings(*item.values())
        elif isinstance(item,list):yield from strings(*item)


def content_family(made,stage):
    """The shell's fonts, theme, screen files and boot splash, copied from
    the template, 01's serif face, the content's prefabs, data, rooms and screens, the glow
    shader and materials, the ambient emitter's prefab and the particle
    configs: sources copied or written from this file."""
    template=json.loads((TEMPLATE/'assets/manifest.json').read_text())
    shell={section:json.loads(json.dumps(template[section])) for section in SHELL_SECTIONS}
    shell['sprites']={name:dict(template['sprites'][name]) for name in SHELL_SPRITES}
    shell['fonts']['serif_bold']=dict(path='fonts/SourceSerif4/SourceSerif4-Bold.ttf')
    shell['font_families']['serif']['faces'].append('serif_bold')
    made.entries.update(entries_of(shell))
    for path in SHELL_ASSETS:
        made.files['assets/'+path]=(TEMPLATE/'assets'/path).read_bytes()
    for entry in [*template['ui_screens'].values(),*shell['sprites'].values()]:
        made.files['assets/'+entry['path']]=(TEMPLATE/'assets'/entry['path']).read_bytes()
    made.files['assets/'+THEME]=themed((TEMPLATE/'assets'/THEME).read_text()).encode()
    made.files['assets/fonts/SourceSerif4/SourceSerif4-Bold.ttf']=SERIF_BOLD.read_bytes()
    for item in sorted(CONTENT.rglob('*')):
        if not item.is_file():continue
        path=item.relative_to(CONTENT).as_posix()
        parts=path.removesuffix('.json').split('/')
        if parts[0]=='prefabs' and len(parts)==2:made.entries[('prefabs',parts[1])]=dict(path=path)
        elif parts[0]=='data' and len(parts)==3:made.entries[('data',parts[1],parts[2])]=dict(path=path)
        elif parts[0] in ('rooms','tilesets') and len(parts)==2:made.entries[(parts[0],parts[1])]=dict(path=path)
        # 01's own screens, beside the template's under `ui/screens/`,
        # which `just repo-check` holds as the template's folder.
        elif parts[0]=='ui' and len(parts)==2 and path.endswith('.json'):
            if ('ui_screens',parts[1]) in made.entries:raise ValueError(f'{path}: the template has the screen `{parts[1]}`')
            path=f'ui/game/{parts[1]}.json';made.entries[('ui_screens',parts[1])]=dict(path=path)
        else:raise ValueError('content outside prefabs/, data/<kind>/, rooms/, tilesets/ and ui/: '+path)
        made.files['assets/'+path]=item.read_bytes()
    # The soft-glow shader is authored in tools/shaders and owned like any output.
    for name in SHADERS:
        path=f'shaders/{name}.wgsl'
        made.files['assets/'+path]=(TOOLS/path).read_bytes()
        made.entries[('shaders','ex10_'+name)]=dict(path=path)
    for name,(shader,f32s) in MATERIALS.items():
        made.entries[('materials','ex10_'+name)]=dict(shader='ex10_'+shader,uniform_defaults=dict(
            vec4=[[0.0]*4 for _ in range(4)],f32s=f32s,i32s=[0]*4))
    # The class of the level's `emitters` objects, tagged `level.ambient`:
    # each object's properties set its emitter's config and seed over this
    # prefab's.
    made.files['assets/prefabs/ambient_emitter.json']=json_bytes(dict(components=dict(
        tags=['level.ambient'],particle_emitter=dict(config='ex10_torch_embers'))))
    made.entries[('prefabs','ex10_ambient_emitter')]=dict(path='prefabs/ambient_emitter.json')
    made.configs=particle_configs()
    for name,data in sorted(made.configs.items()):
        path=f'particles/{name}.json';made.files['assets/'+path]=json_bytes(data)
        made.entries[('particles','ex10_'+name)]=dict(path=path)
    # The hand-authored sounds' registrations.
    made.entries.update(registered(lambda name:name not in SOUNDS))


def bodies_family(made,stage):
    """Each actor's body (`bodies`) as `assets/data/bodies/<actor>.json`."""
    for actor,data in sorted(bodies().items()):
        path=f'data/bodies/{actor}.json'
        made.files['assets/'+path]=json_bytes(data)
        made.entries[('data','bodies',actor)]=dict(path=path)


def registered(chosen):
    """The `sounds.json` registrations of the files `chosen` picks, by
    place. Every registered sound must be synthesized (`sfx.SOUNDS`) or
    explicitly hand-authored."""
    entries={}
    for key,sound in json.loads((TOOLS/'sounds.json').read_text()).items():
        name=sound['path'].removeprefix('sounds/')
        if name not in SOUNDS and sound['path'] not in HAND_AUTHORED_SOUNDS:
            raise ValueError(f"sound {sound['path']} is neither synthesized nor hand-authored")
        if chosen(name):entries[('sounds',key)]=sound
    return entries


def wavs(music):
    """The music and the areas' ambience loops' builder when `music`
    (`sfx.MUSIC`), the sound effects' otherwise: their WAVs and
    registrations."""
    def build(made,stage):
        names={name for name in SOUNDS if (name in MUSIC)==music}
        for name,data in sorted(build_sounds(names).items()):
            if name in LOOPS and (problem:=seam_problem(name,data)):
                raise ValueError(f'loop {name}: {problem}')
            made.files['assets/sounds/'+name]=data
        made.entries.update(registered(names.__contains__))
    return build


# The satchel's draughts (`D-343`): one round flask with a cork, its
# tonic red as the HUD's health liquid or blue as its mana, 36 × 36 as the
# HUD's icons, unlit and on a clear ground, which the satchel's cell frames.
DRAUGHT=36
# Each tonic's body, dark to light, its surface line, its surface's far
# half, its left edge and its underside, in the HUD liquids' symbols
# (`effects.LIQUID_RAMPS`).
DRAUGHT_TONICS={
    'health':(('Θ','M','ϑ','z'),'+','F','M','Θ'),
    'mana':(('И','Й','Й','З'),'Ю','Ю','И','И'),
}


def draught(tonic):
    """A draught's flask, lit by the moon from above and the right: a round
    belly two thirds full of `tonic`, graded as a dome, its surface a lit
    line over its far half; clear glass above it with the night through
    it, lit along its top, rimmed down its right and dark along its left
    and underside, a crisp glint at its upper right; a pale lip and a cork;
    the whole outlined once in `o`. No glow."""
    body,surface,far,left,under=DRAUGHT_TONICS[tonic]
    cx,cy,r,level=17.5,24,10.6,20
    belly={(x,y) for y in range(DRAUGHT) for x in range(DRAUGHT) if (x-cx)**2+(y-cy)**2<=r*r}
    glass=belly|{(x,y) for x in range(15,21) for y in range(10,16)}
    liquid={p for p in glass if p[1]>=level}
    px=grade(liquid,body,light=(0.5,-0.75,0.55),spread=0.2,fall=0.2,bias=0.2)
    for x,y in glass-liquid:
        px[(x,y)]=ramp(0.45+0.35*(x-cx)/r,('β','α','α','δ'),x,y,0.25)
    for x,y in glass:
        if y==level:px[(x,y)]=surface
        elif y==level-1 and abs(x-cx)<r-4.5:px[(x,y)]=far
    for x,y in glass:
        wet=y>=level
        if (x,y-1) not in glass:px[(x,y)]='Ѳ' if x>cx-5 else 'ѣ'
        elif (x+1,y) not in glass and y<=cy+6:px[(x,y)]='ѣ' if wet else 'Ѳ'
        elif (x-1,y) not in glass:px[(x,y)]=left if wet else 'Ѣ'
        elif (x+1,y) not in glass or (x,y+1) not in glass:px[(x,y)]=under
    px.update({(22,17):'Ѵ',(23,18):'Ψ',(23,19):'Ψ',(25,22):'Ѵ'})
    for x in range(14,22):
        px[(x,8)]='Ѵ' if x>17 else 'Ѳ'
        px[(x,9)]='ѣ' if x>18 else 'Ѣ'
    px.update(shade({(x,y) for x in range(15,21) for y in range(4,8)},'a',light='П',shadow='"',back='"',rim='У'))
    px[(16,5)]=px[(19,6)]='"'
    return outline(px,'o',(DRAUGHT,DRAUGHT))


def items_family(made,stage):
    """The draughts' files and entries, written here rather than as
    `made.images`, whose check sizes a sprite `art` doesn't list at 64 px;
    their family file's `expect` holds them to 36 × 36."""
    for tonic in DRAUGHT_TONICS:
        name=f'icon_{tonic}_draught';path=f'sprites/{name}.png'
        made.files['assets/'+path]=png(to_image(draught(tonic),(DRAUGHT,DRAUGHT)))
        made.entries[('sprites','ex10_'+name)]=dict(path=path,filter='nearest')


# Every output's family by name and its builder, `build(made, stage)`. Each
# is a file in `families/` that runs this script with `--family`, and its
# `uses` name the families whose code or art its outputs draw on, which
# build first: the art's, whose sprites the level then reads, then the
# sources' and the sounds'. An output drawn from another family's art is
# that family's, as each summon's icon is its enemy's
# (`effects.ICON_FAMILIES`), and draws on the code of the families its
# family uses: the icons' tiles are the effects', and scenery and the
# backdrops draw with the terrain's masonry and rock. The level uses every
# family whose art it reads, which `checks` holds. Each family's inputs are
# all of this folder's code and data, so a change to shared code
# (`pixels.py`, `art.py`, `palette.json`, `actors.py`'s rig helpers,
# `terrain.RELIEF_PREFIXES`) builds every family again.
FAMILIES={
    'player':art('player'),
    'projectiles':art('projectiles'),
    'balls':art('balls'),
    'dummy':art('dummy'),
    **{enemy:art(enemy) for enemy in ('wisp','crawler','beetle','bat','troll','goblin')},
    'stones':art('stones'),
    'scenery':art('scenery'),
    'props':art('props'),
    'terrain':art('terrain'),
    'backdrops':art('backdrops'),
    'effects':art('effects'),
    'tomes':art('tomes'),
    # The satchel's draughts, drawn here (`draught`).
    'items':items_family,
    # The actors' bodies, from their rigs' table and the hurtboxes their ice
    # is fitted to.
    'bodies':bodies_family,
    # The map, from the tiles and scenery, the pickups' orbs and the tomes'
    # books; source-driven, so never locked (`D-223`), as `content` is.
    'level':level_family,
    'content':content_family,
    'sounds':wavs(False),
    'music':wavs(True),
}


def entries_of(manifest):
    """Each manifest entry by its place: `(section, key)`, `(section,
    kind, key)` under `data`, and a list, the fallback chain, whole as
    `(section,)`."""
    entries={}
    for section,value in manifest.items():
        if isinstance(value,list):entries[(section,)]=value
        elif section=='data':entries.update({(section,kind,key):entry for kind,group in value.items() for key,entry in group.items()})
        else:entries.update({(section,key):entry for key,entry in value.items()})
    return entries


def manifest_of(entries):
    manifest={section:{} for section in ['sprites','animations','tilemaps','particles','shaders','materials','prefabs','sounds']}
    for place,entry in entries.items():
        *path,key=place;group=manifest
        if not path:manifest[key]=entry;continue
        for part in path:group=group.setdefault(part,{})
        group[key]=entry
    return manifest


class Stage:
    """The game as a family's build reads it: a file at its copy under
    `root` when there is one, else the tree's. `tungsten asset build`'s
    stage holds the manifest's folder with the finished families' outputs
    laid over it, and the manifest as it will be written."""

    def __init__(self,root):
        self.root,self.decoded=Path(root),None

    def path(self,rel):
        """Game file `rel` where the build reads it: the stage's copy when
        there is one, else the tree's, as the stage lacks a rebuilt family's
        former files until it finishes (the level's own decks, when it
        builds). A file no family makes any more fails the build still, at
        its load of the stage's manifest."""
        staged=self.root/rel
        return staged if staged.is_file() else ROOT/rel

    def manifest(self):
        return json.loads(self.path('assets/manifest.json').read_text())

    def kept(self):
        """The sprites, lit names and particle configs the manifest lists,
        by name, every family's: decoded once."""
        if self.decoded is None:
            from PIL import Image
            sprites,lit,configs={},set(),{}
            manifest=self.manifest()
            for key,entry in manifest.get('sprites',{}).items():
                name=key.removeprefix('ex10_')
                with Image.open(self.path('assets/'+entry['path'])) as im:sprites[name]=im.copy()
                if 'normal_map' in entry:lit.add(name)
            for key,entry in manifest.get('particles',{}).items():
                configs[key.removeprefix('ex10_')]=json.loads(self.path('assets/'+entry['path']).read_text())
            self.decoded=sprites,lit,configs
        return self.decoded


def sprite_files(made):
    """`made`'s sprites, the lit ones' normal and emissive maps, its clips
    and the wizard's anchors as files, with their manifest entries."""
    for name,im in sorted(made.images.items()):
        path=f'sprites/{name}.png'
        made.files['assets/'+path]=png(im)
        # Glow gradients are sampled smoothly; everything else stays crisp pixel art.
        entry=dict(path=path,filter='linear' if name in LINEAR_FILTER else 'nearest')
        if name in made.lit:
            normal,emissive=auxiliary(im,relief(name))
            for key,suffix,img in [('normal_map','n',normal),('emissive_mask','e',emissive)]:
                path=f'sprites/{name}_{suffix}.png';entry[key]=path
                made.files['assets/'+path]=png(img)
        if name in SPRITE_POINTS:entry['points']=SPRITE_POINTS[name]
        made.entries[('sprites','ex10_'+name)]=entry
    for name,data in sorted(made.animations.items()):
        path=f'animations/{name}.json';made.files['assets/'+path]=json_bytes(data)
        made.entries[('animations','ex10_'+name)]=dict(path=path)
    if made.anchors:
        # Where each wizard frame's staff orb sits, which the staff light's glow follows.
        path='data/lantern_anchors/player.json'
        made.files['assets/'+path]=json_bytes({'ex10_'+name:anchor for name,anchor in sorted(made.anchors.items())})
        made.entries[('data','lantern_anchors','player')]=dict(path=path)


def owners(outs):
    """Each sprite's and clip's family by name: the inventory's, as the last
    build left it, under each fragment this build has written. `outs` is
    the build's folder of family outputs, a folder a family, where
    `tungsten asset build` keeps them until it ends; None outside a build."""
    fragments=sorted(outs.glob('*/assets/manifest.json')) if outs else []
    built={f.parents[1].name:json.loads(f.read_text()) for f in fragments if f.parents[1].name in FAMILIES}
    inventory=TOOLS/'outputs.json'
    owned={}
    for family,record in (json.loads(inventory.read_text()) if inventory.is_file() else {}).items():
        if family in built:continue
        for entry in record['entries']:
            section,_,key=entry.partition('.')
            if section in ('sprites','animations'):owned[key.removeprefix('ex10_')]=family
    for family,fragment in built.items():
        for section in ('sprites','animations'):
            owned.update({key.removeprefix('ex10_'):family for key in fragment.get(section,{})})
    return owned


def check_level_uses(owned,read):
    """The level reads art only from the families its family file says it
    uses, which build before it."""
    uses=set(json.loads((TOOLS/'families/level.json').read_text())['uses'])
    if undeclared:=sorted({owned[name] for name in read if name in owned}-{'level'}-uses):
        raise ValueError(f"the level reads the art of {', '.join(undeclared)}: add it to families/level.json's uses")


def pinned():
    if pillow_version!='12.3.0':raise RuntimeError('Use tools/requirements.txt: Pillow==12.3.0')


def build(name,out,stage):
    """Family `name`'s build: its files under `out` at their paths in the
    game, and its entries as the fragment `out/assets/manifest.json`."""
    pinned();m=Made();FAMILIES[name](m,stage)
    validate_sprites(m.images,m.lit);sprite_files(m)
    for path,data in m.files.items():
        target=out/path;target.parent.mkdir(parents=True,exist_ok=True);target.write_bytes(data)
    write_json(out/'assets/manifest.json',{section:value for section,value in manifest_of(m.entries).items() if value})


def checks(out,stage):
    """The `checks` family's build, which uses every other family and writes
    nothing: the whole set's checks over the stage, once every family is
    built. The sprites' sets, the ice's and the frost's fits and the bodies,
    then the level, built again in memory: the art it reads against its
    uses, and the references. The other families' fragments sit beside
    `out` when the stage is a build's."""
    pinned();sprites,_,configs=stage.kept()
    validate_sets(sprites);check_ice_fits(sprites);check_frost_fits(sprites);check_bodies(bodies())
    level=Made();level_family(level,stage)
    check_level_uses(owners(out.parent if stage.root!=ROOT else None),level.read)
    validate_references(stage.manifest(),configs,level.source)


def validate_references(manifest,configs,source):
    # 01 loads its manifest as its only root, so IDs need only be unique in
    # it; the art's keep their `ex10_` prefix, the shell's take theirs. A
    # clip's, a particle config's and a tile's sprite and a material's shader
    # are `tungsten check`'s, which `just level-check` runs after this.
    for section in ('sprites','animations','particles'):
        shell=SHELL_SPRITES if section=='sprites' else ()
        if any(not s.startswith('ex10_') and s not in shell for s in manifest[section]):raise ValueError('unprefixed '+section+' ID')
    # The level's own, when it is built.
    if source is None:return
    for p in source['props']:
        if p['animation'] and p['animation'] not in manifest['animations']:raise ValueError('unknown prop animation')
    if sum(configs[p['config'].removeprefix('ex10_')]['max_alive'] for p in source['emitters'])>256:raise ValueError('ambient cap exceeds 256')
    if len({p['seed'] for p in source['emitters']})!=len(source['emitters']):raise ValueError('duplicate emitter seed')


def floating_report():
    """`--floating`: the level built in memory, every piece that floats
    (`placement.floating`) and a total; exit 1 on any."""
    images,lit,animations,anchors=build_art();mirror_facing(images,lit,animations)
    tiled,source,_=build_level(images,lit,check=False)
    lines=floating(source,tiled,images)
    for line in lines:print(line)
    print(f'floating: {len(lines)} pieces' if lines else 'no floating scenery')
    raise SystemExit(1 if lines else 0)


def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--family',choices=[*FAMILIES,'checks'],metavar='NAME',
                        help='build this family, as `tungsten asset build` does: '+', '.join([*FAMILIES,'checks']))
    parser.add_argument('--out',type=Path,help="the folder its files go under, at their paths in the game")
    parser.add_argument('--stage',type=Path,help="the game as the build stages it, read over the tree (default: the tree)")
    parser.add_argument('--floating',action='store_true',help='list the scenery that floats and exit 1 on any')
    args=parser.parse_args()
    if args.floating:floating_report()
    if args.family is None or args.out is None:
        parser.error('name a --family and its --out, or run `tungsten asset build` from the game\'s folder')
    stage=Stage(args.stage or ROOT)
    if args.family=='checks':checks(args.out,stage)
    else:build(args.family,args.out,stage)


if __name__=='__main__':main()
