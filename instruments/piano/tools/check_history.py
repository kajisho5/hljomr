"""EXP-PNO-25. Compare --cut-history from the base and corrected CLAP."""
import argparse
from pathlib import Path

import numpy as np

from check_climate import pack
from check_modes import DEST


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("before", type=Path, help="old CLAP results directory")
    parser.add_argument("--pack", action="store_true")
    args = parser.parse_args()

    def load(path, name):
        x = np.fromfile(path / f"{name}.f32", "<f4").astype(float)
        assert len(x) == 115200 and np.isfinite(x).all() and abs(x).max() < .95
        return x

    old = load(args.before, "cancelled")
    new = load(Path("results"), "cancelled")
    other = load(Path("results"), "sounding")
    np.testing.assert_array_equal(old[:38400], new[:38400])
    np.testing.assert_array_equal(other, load(args.before, "sounding"))
    for tag, x, cut in (("before", old, 81600), ("after", new, 38400), ("other", other, 81600)):
        assert np.any(x[cut:cut+143]) and not np.any(x[cut+143:])
        print(tag, "last nonzero frame", int(np.flatnonzero(x)[-1]))
        if args.pack:
            DEST.mkdir(exist_ok=True, parents=True)
            pack("cut", tag, x, 8, DEST)


if __name__ == "__main__":
    main()
