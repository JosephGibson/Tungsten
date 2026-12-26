"""The game's sounds, synthesized and written as 16-bit mono PCM WAV.

Everything is built from the toolkit's `synth` primitives, xorshift noise,
one-pole filters and the loop renderer, with pulse, triangle and sine
oscillators and exponential envelopes, so regeneration is byte-identical.
Each sound is normalized to a -2 dBFS peak. The three music loops render one
bar past their end and fold that tail onto their start, so each repeats at
its bar line without a click, and a loop whose seam jumps further than it
does inside fails the run. It is the `sounds` family's builder
(`tools/families/sounds.json`), which `tungsten asset build` runs.

    python3 -B tools/sounds.py            # write assets/sounds/
    python3 -B tools/sounds.py --out DIR  # write DIR instead
"""
import argparse
import math
import pathlib
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from toolkit.synth import (  # noqa: E402
    RATE, LowPass, Noise, encode, finish, glide, melody, mix, note, render_loop, seam_problem)

SOUNDS = pathlib.Path(__file__).resolve().parent.parent / 'assets' / 'sounds'


def pulse(phase, duty):
    """A pulse wave at `phase` cycles: +1 for `duty` of each cycle, else -1."""
    return 1.0 if phase % 1.0 < duty else -1.0


def triangle(phase):
    """A triangle wave at `phase` cycles."""
    return 4.0 * abs(phase % 1.0 - 0.5) - 1.0


def blip(duration, start, end, duty, decay, seed):
    """A short pulse chirp from `start` to `end` Hz, with a breath of noise."""
    noise, low = Noise(seed), LowPass()
    samples, phase = [], 0.0
    for i in range(int(duration * RATE)):
        t = i / RATE
        phase += glide(start, end, t / duration) / RATE
        tone = pulse(phase, duty) * 0.6 + math.sin(math.tau * phase) * 0.4
        breath = low(noise(), 4000) * math.exp(-t / 0.006)
        samples.append((tone + 0.5 * breath) * math.exp(-t / decay))
    return samples


def ui_move():
    """A soft tick as focus moves."""
    return finish(blip(0.05, 1320, 1180, 0.25, 0.018, 0x0A11), fade_in=0.001)


def ui_select():
    """Two quick rising notes: a choice taken."""
    first = blip(0.045, note('E6'), note('E6'), 0.25, 0.03, 0x5E1E)
    second = blip(0.075, note('B6'), note('B6'), 0.25, 0.04, 0x5E1F)
    return finish(first + second, fade_in=0.001)


def ui_back():
    """Two quick falling notes: a step back."""
    first = blip(0.045, note('B5'), note('B5'), 0.5, 0.03, 0xBAC0)
    second = blip(0.07, note('E5'), note('E5'), 0.5, 0.035, 0xBAC1)
    return finish(first + second, fade_in=0.001)


def hit():
    """A knock: a short pitch-dropping thump under a crack of noise."""
    duration = 0.18
    noise, low, high = Noise(0x417C), LowPass(), LowPass()
    samples, phase = [], 0.0
    for i in range(int(duration * RATE)):
        t = i / RATE
        n = noise()
        crack = (low(n, 5200) - high(n, 1200)) * math.exp(-t / 0.018)
        phase += glide(240, 70, min(1.0, t / 0.09)) / RATE
        thump = math.sin(math.tau * phase) * min(1.0, t / 0.002) * math.exp(-t / 0.05)
        samples.append(math.tanh(1.4 * (1.3 * crack + thump)))
    return finish(samples, fade_in=0.0005)


def hurt():
    """The player hurt: a dull crunch over a pulse grunt dropping from 330 to
    90 Hz, lower and longer than `hit`."""
    duration = 0.26
    noise, low, high = Noise(0x4E27), LowPass(), LowPass()
    samples, phase = [], 0.0
    for i in range(int(duration * RATE)):
        t = i / RATE
        n = noise()
        crunch = (low(n, 2200) - high(n, 300)) * math.exp(-t / 0.035)
        phase += glide(330, 90, min(1.0, t / 0.16)) / RATE
        grunt = (pulse(phase, 0.35) + math.sin(math.tau * phase)) * 0.5 * math.exp(-t / 0.09)
        samples.append(math.tanh(1.8 * (1.1 * crunch + grunt)))
    return finish(samples, fade_in=0.0005, fade_out=0.03)


def game_over():
    """The game-over sting: a pulse line falling A4, F4, D4, G#3, then a low
    boom under an A minor chord in triangles that fades over a second."""
    step = int(0.14 * RATE)
    events = [(at * step, tone(note(name), 0.13, lambda p: pulse(p, 0.25), 0.25, 0.35))
              for at, name in enumerate(('A4', 'F4', 'D4', 'G#3'))]
    events.append((4 * step, kick(0xDEAD, 1.0)))
    events += [(4 * step, tone(note(name), 1.1, triangle, 0.7, 0.25, release=0.3))
               for name in ('A2', 'E3', 'A3', 'C4')]
    return finish(mix(4 * step + int(1.5 * RATE), events), fade_out=0.2)


def tone(freq, seconds, wave_fn, decay, level, release=0.02):
    """`seconds` of a held note through `wave_fn(phase)`, decaying, with a
    short release so it never clicks off."""
    count = int(seconds * RATE)
    tail = int(release * RATE)
    out = []
    for i in range(count + tail):
        t = i / RATE
        gate = 1.0 if i < count else 1.0 - (i - count) / tail
        attack = min(1.0, i / (0.004 * RATE))
        out.append(wave_fn(freq * t) * level * attack * gate * math.exp(-t / decay))
    return out


def kick(seed, level=1.0):
    """A drum: a sine dropping from 140 to 45 Hz with a click of noise."""
    noise, low = Noise(seed), LowPass()
    out, phase = [], 0.0
    for i in range(int(0.3 * RATE)):
        t = i / RATE
        phase += glide(140, 45, min(1.0, t / 0.12)) / RATE
        click = low(noise(), 3000) * math.exp(-t / 0.004)
        out.append(level * (math.sin(math.tau * phase) * math.exp(-t / 0.11) + 0.4 * click))
    return out


def snare(seed, level=1.0, decay=0.11):
    """A drum: band-passed noise over a 190 Hz body."""
    noise, low, high = Noise(seed), LowPass(), LowPass()
    out = []
    for i in range(int(0.25 * RATE)):
        t = i / RATE
        n = noise()
        rattle = (low(n, 7000) - high(n, 1100)) * math.exp(-t / decay)
        body = math.sin(math.tau * 190 * t) * math.exp(-t / 0.05)
        out.append(level * (rattle + 0.5 * body))
    return out


def hat(seed, level, decay, length=0.25):
    """A cymbal: high-passed noise, closed with a short `decay`, open with a
    long one."""
    noise, low = Noise(seed), LowPass()
    out = []
    for i in range(int(length * RATE)):
        t = i / RATE
        n = noise()
        out.append(level * (n - low(n, 7500)) * math.exp(-t / decay))
    return out


def music_pause():
    """An original two-bar syncopated breakbeat at 105 BPM: kick, snare with
    ghost notes, closed and open hats, its pattern written here."""
    beat = RATE * 60 // 105  # 12,600 samples
    sixteenth = beat // 4
    # Sixteenths across two bars: K kick, S snare, g ghost snare,
    # h closed hat, o open hat.
    lanes = {
        'K': 'K......K..K.....' 'K..K......K.....',
        'S': '....S.......S...' '....S.......S...',
        'g': '.........g.....g' '.g.....g......g.',
        'h': 'h.h.h.h.h.h.h...' 'h.h.h.h.h.h.h...',
        'o': '..............o.' '..............o.',
    }
    events = []
    for lane, steps in lanes.items():
        for step, mark in enumerate(steps):
            if mark == '.':
                continue
            start = step * sixteenth
            seed = 0xB000 + ord(lane) * 64 + step
            voice = {
                'K': lambda: kick(seed, 1.0),
                'S': lambda: snare(seed, 0.7),
                'g': lambda: snare(seed, 0.16, 0.04),
                'h': lambda: hat(seed, 0.2, 0.025, 0.08),
                'o': lambda: hat(seed, 0.22, 0.16, 2 * sixteenth / RATE),
            }[lane]()
            events.append((start, voice))
    return render_loop(2, beat, events)


def music_title():
    """An original four-bar title theme at 112 BPM in C major: a pulse lead
    over C, G, Am and F, a triangle bass, a soft arpeggio and light drums."""
    beat = RATE * 60 // 112  # 11,812 samples
    eighth = beat // 2
    chords = [('C', 'E', 'G'), ('G', 'B', 'D'), ('A', 'C', 'E'), ('F', 'A', 'C')]
    # The lead in eighths; '-' holds the note before, '.' rests.
    lead = ('E5 - G5 C6 B5 - G5 - '
            'D5 - G5 B5 A5 - G5 - '
            'C5 - E5 A5 G5 - E5 - '
            'F5 - A5 C6 B5 - G5 .')
    events = melody(lead, eighth, lambda freq, held: tone(
        freq, held * eighth / RATE - 0.02, lambda p: pulse(p, 0.25), 0.7, 0.3))
    for bar, (root, third, fifth) in enumerate(chords):
        bar_start = bar * 4 * beat
        # The bass: root, root, fifth, octave in quarters.
        for step, name in enumerate([root + '2', root + '2', fifth + '2', root + '3']):
            voice = tone(note(name), beat / RATE - 0.02, triangle, 0.6, 0.5)
            events.append((bar_start + step * beat, voice))
        # The arpeggio in eighths, soft, an octave over the bass's top.
        for step, name in enumerate([root + '4', third + '4', fifth + '4', third + '4'] * 2):
            voice = tone(note(name), eighth / RATE - 0.01, lambda p: pulse(p, 0.5), 0.1, 0.08)
            events.append((bar_start + step * eighth, voice))
        # The drums: a kick on one and three, a soft snare on two and four,
        # hats on the off-beats.
        for quarter in range(4):
            start = bar_start + quarter * beat
            if quarter in (0, 2):
                events.append((start, kick(0x7100 + bar * 4 + quarter, 0.6)))
            else:
                events.append((start, snare(0x5100 + bar * 4 + quarter, 0.25, 0.06)))
            events.append((start + eighth, hat(0x4100 + bar * 4 + quarter, 0.15, 0.02, 0.06)))
    return render_loop(4, beat, events)


def music_over():
    """An original two-bar dirge at 72 BPM in D minor: held triangle chords
    on Dm, Bb, Gm and A over a sine bass, a slow pulse line, and a heartbeat
    on each bar's first beat."""
    beat = RATE * 60 // 72  # 18,375 samples
    chords = [('D3', 'F3', 'A3'), ('Bb2', 'D3', 'F3'), ('G2', 'Bb2', 'D3'), ('A2', 'C#3', 'E3')]
    events = []
    for at, names in enumerate(chords):
        held = 2 * beat / RATE - 0.05
        for name in names:
            events.append((at * 2 * beat, tone(note(name), held, triangle, 1.6, 0.2, release=0.08)))
        bass = tone(note(names[0]) / 2, held, lambda p: math.sin(math.tau * p), 1.2, 0.4, 0.08)
        events.append((at * 2 * beat, bass))
    for at, name in enumerate(('A4', 'F4', 'D4', 'E4', 'F4', 'D4', 'C#4', 'E4')):
        voice = tone(note(name), beat / RATE - 0.06, lambda p: pulse(p, 0.125), 0.5, 0.16)
        events.append((at * beat, voice))
    for bar in range(2):
        events.append((bar * 4 * beat, kick(0xBEA0 + bar, 0.7)))
        events.append((bar * 4 * beat + beat // 3, kick(0xBEB0 + bar, 0.45)))
    return render_loop(2, beat, events)


LOOPS = {
    'music_title.wav': 16 * (RATE * 60 // 112),
    'music_pause.wav': 8 * (RATE * 60 // 105),
    'music_over.wav': 8 * (RATE * 60 // 72),
}


def swing():
    """A blade through the air: noise swept up and down over a sixth of a
    second."""
    duration = 0.17
    noise, low, high = Noise(0x51C7), LowPass(), LowPass()
    samples = []
    for i in range(int(duration * RATE)):
        p = i / (duration * RATE)
        n = noise()
        rush = low(n, 900 + 3600 * math.sin(math.pi * p)) - high(n, 500)
        samples.append(rush * math.sin(math.pi * p) ** 1.5)
    return finish(samples, fade_in=0.002, fade_out=0.02)


def shot():
    """A heavy gun: a crack over a drum that drops, and its tail."""
    noise, low = Noise(0x6017), LowPass()
    samples, phase = [], 0.0
    for i in range(int(0.34 * RATE)):
        t = i / RATE
        phase += glide(170, 42, min(1.0, t / 0.1)) / RATE
        crack = low(noise(), 5200) * math.exp(-t / 0.035)
        body = math.sin(math.tau * phase) * math.exp(-t / 0.1)
        samples.append(math.tanh(1.9 * (1.2 * crack + body)))
    return finish(samples, fade_in=0.0005, fade_out=0.05)


def bell():
    """A rite: a bell's three partials, a little out of true."""
    count = int(0.9 * RATE)
    parts = ((392.0, 0.5, 0.5), (789.0, 0.3, 0.3), (1181.0, 0.16, 0.2))
    samples = []
    for i in range(count):
        t = i / RATE
        samples.append(sum(level * math.sin(math.tau * freq * t) * math.exp(-t / decay)
                           for freq, level, decay in parts))
    return finish(samples, fade_in=0.001, fade_out=0.1)


def power():
    """A forbidden power: a low fifth that swells and beats."""
    count = int(0.6 * RATE)
    noise, low = Noise(0x0DD5), LowPass()
    samples = []
    for i in range(count):
        t = i / RATE
        swell = math.sin(math.pi * i / count)
        hum = pulse(58 * t, 0.4) * 0.4 + pulse(87.6 * t, 0.4) * 0.3
        samples.append(swell * (hum + 0.5 * low(noise(), 700)))
    return finish(samples, fade_in=0.01, fade_out=0.08)


def fall():
    """A body down: two dull knocks."""
    first, second = kick(0xFA11, 0.9), kick(0xFA12, 0.6)
    return finish(mix(int(0.42 * RATE), [(0, first), (int(0.12 * RATE), second)]), fade_out=0.05)


def growl():
    """A demon's warning: a rough breath that rises and drops."""
    count = int(0.55 * RATE)
    noise, low, high = Noise(0x6A17), LowPass(), LowPass()
    samples, phase = [], 0.0
    for i in range(count):
        p = i / count
        phase += (62 + 46 * math.sin(math.pi * p)) / RATE
        n = noise()
        breath = (low(n, 1500) - high(n, 260)) * 0.7
        throat = pulse(phase, 0.22) * (0.6 + 0.4 * math.sin(math.tau * 23 * i / RATE))
        samples.append(math.sin(math.pi * p) ** 0.7 * (throat * 0.6 + breath))
    return finish(samples, fade_in=0.01, fade_out=0.06)


def click():
    """A raider's warning: a bolt drawn and let go."""
    first = blip(0.03, 900, 500, 0.4, 0.012, 0xC11C)
    second = blip(0.05, 620, 300, 0.4, 0.02, 0xC11D)
    gap = [0.0] * int(0.09 * RATE)
    return finish(first + gap + second, fade_in=0.0005)


def build_sounds():
    """Return `{file name: WAV bytes}` for every sound."""
    return {
        'ui_move.wav': ui_move(),
        'ui_select.wav': ui_select(),
        'ui_back.wav': ui_back(),
        'game_over.wav': game_over(),
        'hit.wav': hit(),
        'hurt.wav': hurt(),
        'swing.wav': swing(),
        'shot.wav': shot(),
        'bell.wav': bell(),
        'power.wav': power(),
        'fall.wav': fall(),
        'growl.wav': growl(),
        'click.wav': click(),
        'music_title.wav': encode(music_title()),
        'music_pause.wav': encode(music_pause()),
        'music_over.wav': encode(music_over()),
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument('--out', type=pathlib.Path, default=SOUNDS,
                        help='the folder to write, assets/sounds/ by default')
    args = parser.parse_args()
    sounds = build_sounds()
    failed = False
    for name, data in sounds.items():
        if name in LOOPS and (problem := seam_problem(name, data, LOOPS)):
            print(f'{name}: {problem}', file=sys.stderr)
            failed = True
    if failed:
        return 1
    args.out.mkdir(parents=True, exist_ok=True)
    for name, data in sounds.items():
        (args.out / name).write_bytes(data)
    print(f'wrote {len(sounds)} sounds to {args.out}')
    return 0


if __name__ == '__main__':
    sys.exit(main())
