"""EXP-PNO-1841. Write four conditions for each of six notes to a NEW directory.
Use the pre-normalization stereo pressure. The printed values are signed
level changes relative to each partial band at 100 ms. No reference required.
"""
import csv
from itertools import product
from pathlib import Path
import sys
import numpy as np
from scipy.signal import butter, sosfiltfilt
from decay import bands
from study import MODEL, run


def late(y, key):
    """Independent check against moving a beat minimum onto a single window."""
    f0 = 440 * 2 ** ((key - 69) / 12)
    for h in range(1, 5):
        f = h * f0
        sos = butter(4, [f - 25, f + 25], fs=48000, btype='bandpass', output='sos')
        p = np.mean(sosfiltfilt(sos, y, axis=0) ** 2, axis=1)
        # 150 ms of pre-roll. Compare 2-4 s to 50-150 ms after the note.
        yield 10 * np.log10(p[103200:199200].mean() / p[9600:14400].mean())


def experiment(exe, directory):
    root = Path(directory)
    root.mkdir(exist_ok=False)
    with (root / 'bands.csv').open('w', newline='') as output:
        writer = csv.writer(output)
        writer.writerow(['key', 'spread', 'frame'] +
                        [f'H{h}_{t}s' for t in (1, 3) for h in range(1, 5)] +
                        [f'H{h}_2to4s' for h in range(1, 5)])
        for key, ratio, load in product((68, 57, 60, 65, 69, 71), (1., 1.18), (0, 300)):
            model = MODEL.replace('spread=1.18', f'spread={ratio}').replace(
                'frame=300', f'frame={load}')
            slot = root / f'k{key}-u{ratio}-r{load}'
            y = run(exe, slot, key, model=model)
            writer.writerow([key, ratio, load, *bands(y, key, .1), *late(y, key)])
            output.flush()


if __name__ == '__main__':
    experiment(*sys.argv[1:])
