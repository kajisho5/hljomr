"""Grand offline trials 1853-1861. No reference audio or plug-in required.
python motion.py EXE NEW_DIRECTORY 67 R233 --cross
python motion.py EXE NEW_DIRECTORY 68 76 --cross
"""
import argparse
import shutil
from pathlib import Path

import numpy as np
from energy import BODY
from observe import render
from study import run


def setting(base, **updates):
    parts = [p for p in base.split('+') if p.split('=')[0] not in updates]
    return '+'.join(parts + [f'{k}={v}' for k, v in updates.items()])


CROSS = setting(BODY, arm=0.020, direction=0)
EVEN = setting(CROSS, spread=0.95)
FLOAT = dict(check=0.028, carry=1, drag=2.5, pivot=9.7)
MOTION = setting(EVEN, **FLOAT)
FULL = MOTION + '+dense'


def band(x, key, h):
    """First two seconds after MIDI, stereo Hann power, relative to H1."""
    a = x[7200:103200]
    power = np.sum(abs(np.fft.rfft(a * np.hanning(len(a))[:, None], axis=0))**2, axis=1)
    f = np.fft.rfftfreq(len(a), 1/48000)
    f0 = 440 * 2**((key-69)/12)
    region = abs(f - h*f0) < max(32, .023*f0*h)
    return 10*np.log10(power[region].sum()/power[abs(f - f0) < 30].sum())


def span(x, gap):
    """Attack range in dB across strikes 4..9; gap in integer milliseconds."""
    energy = []
    for i in range(3, 9):
        start = 48*(150 + gap*i)
        energy.append(np.mean(x[start:start+4800]**2))
    return 10*np.log10(max(energy)/min(energy))


def contrast(x, gap):
    """Median dB change from -38..-8 ms to 0..35 ms for hits 4..9."""
    rise = []
    for i in range(3, 9):
        t = 48*(150 + gap*i)
        lead = np.mean(x[t-38*48:t-8*48]**2)
        rise.append(10*np.log10(np.mean(x[t:t+35*48]**2)/lead))
    return np.median(rise)


def compare(exe, root, key, event, cross=False, rate=48000):
    root.mkdir(exist_ok=False)
    for name, model in [('1850', BODY), ('1859', MOTION), ('1860', FULL)]:
        run(exe, root/name, key, event, rate, model)
    if cross:
        # Both models have the same force coordinates. Only the modes
        # retained for propagating each force to pressure are exchanged.
        for driver, radiator in [('1859','1860'), ('1860','1859')]:
            d = root/f'{driver}-to-{radiator}'
            d.mkdir()
            for source, suffix in [(driver,'ports'), (radiator,'plate')]:
                shutil.copyfile(root/source/f'board.{suffix}', d/f'board.{suffix}')
            y = render(d/'board', rate=rate, pose='seat')
            y.astype('<f4').tofile(d/'pressure.f32')
    for p in sorted(root.glob('*/pressure.f32')):
        x = np.fromfile(p, '<f4').astype(float).reshape(-1, 2)
        assert np.isfinite(x).all()
        print(p.parent.name, 'H2..H7', [round(float(band(x, key, h)), 2) for h in range(2,8)])
        if event.startswith('R') and event[1:].isdigit():
            gap = int(event[1:])
            print('span dB', span(x, gap), 'contrast dB', contrast(x, gap))


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('exe', type=Path)
    parser.add_argument('root', type=Path)
    parser.add_argument('key', type=int)
    parser.add_argument('event')
    parser.add_argument('--rate', type=int, default=48000, choices=(48000,96000,192000))
    parser.add_argument('--cross', action='store_true')
    compare(**vars(parser.parse_args()))
