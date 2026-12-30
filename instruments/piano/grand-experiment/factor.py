"""EXP-PNO-1841. Write four conditions for each of six notes to a NEW directory.
Use the pre-normalization stereo pressure. The printed values are signed
level changes relative to each partial band at 100 ms. No reference required.
"""
import csv
from itertools import product
from pathlib import Path
import sys
from decay import bands
from study import MODEL, run


def experiment(exe, directory):
    root = Path(directory)
    root.mkdir(exist_ok=False)
    with (root / 'bands.csv').open('w', newline='') as output:
        writer = csv.writer(output)
        writer.writerow(['key', 'spread', 'frame'] +
                        [f'H{h}_{t}s' for t in (1, 3) for h in range(1, 5)])
        for key, ratio, load in product((68, 57, 60, 65, 69, 71), (1., 1.18), (0, 300)):
            model = MODEL.replace('spread=1.18', f'spread={ratio}').replace(
                'frame=300', f'frame={load}')
            slot = root / f'k{key}-u{ratio}-r{load}'
            y = run(exe, slot, key, model=model)
            writer.writerow([key, ratio, load, *bands(y, key, .1)])
            output.flush()


if __name__ == '__main__':
    experiment(*sys.argv[1:])
