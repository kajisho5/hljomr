"""Measure the 33 struck instruments of this study. Needs NumPy.

usage: measure.py            write keys.csv and instruments.csv next to this file
       measure.py pieces OUT render the I-077 passage of each instrument with the old and the new model

Build first: cargo build --release --locked in shared/keisan and in shared/keisan-strike.
"""
import csv
import importlib.util
import subprocess
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
NEW = ROOT / "shared/keisan-strike/target/release/keisan-strike"
OLD = ROOT / "shared/keisan/target/release/render"
RATE, FORCES = 48_000, (.24, .6, .94)


def instruments():
    lines = subprocess.run([NEW, "list"], check=True, capture_output=True, text=True).stdout.splitlines()
    return [(name, int(low), int(high)) for name, low, high in map(str.split, lines)]


def scan(name, count, folder, *options):
    """Every key at three strengths, one second each, without the room: key, strength, channel, sample."""
    path = folder / f"{name}.f32"
    subprocess.run([NEW, name, "scan", path, *options], check=True)
    x = np.fromfile(path, "<f4").astype(float).reshape(count, 3, RATE, 2).transpose(0, 1, 3, 2)
    path.unlink()
    return x


def level(x):
    """Energy of both channels in the first 0.4 s, in dB. Sound below about 150 Hz counts less, as in the program."""
    spectrum = np.abs(np.fft.rfft(x[..., :int(.4 * RATE)])) ** 2
    f = np.fft.rfftfreq(int(.4 * RATE), 1 / RATE)
    return 10 * np.log10((spectrum * f ** 2 / (f ** 2 + 150 ** 2)).sum((-1, -2)) + 1e-30)


def centre(x):
    spectrum = (np.abs(np.fft.rfft(x)) ** 2).sum(-2)
    return (spectrum * np.fft.rfftfreq(x.shape[-1], 1 / RATE)).sum(-1) / spectrum.sum(-1)


def fall(x):
    """Seconds from the loudest 10 ms until the sound stays 20 dB weaker. Empty if it takes longer than the scan."""
    size = (x[:, :RATE // 480 * 480] ** 2).sum(0).reshape(-1, 480).mean(1)
    top = size.argmax()
    loud = np.nonzero(size[top:] > size[top] / 100)[0][-1] + 1
    return "" if top + loud >= len(size) else f"{loud * .01:.2f}"


def one(row, folder):
    name, low, high = row
    count = high - low + 1
    flat, even = scan(name, count, folder, "--flat"), scan(name, count, folder)
    raw, done, bright = level(flat), level(even), centre(even)
    keys = [dict(instrument=name, key=low + i, force=f, level_without_correction_db=f"{raw[i, j]:.2f}",
                 level_db=f"{done[i, j]:.2f}", spectral_centre_hz=f"{bright[i, j]:.0f}", fall_20_db_s=fall(even[i, j]))
            for i in range(count) for j, f in enumerate(FORCES)]

    def step(x):
        return np.abs(np.diff(x[:, 1])).max()

    def mean(j):
        return f"{np.exp(np.log(bright[:, j]).mean()):.0f}"

    return keys, dict(instrument=name, low_key=low, high_key=high,
                      soft_to_loud_without_correction_db=f"{(raw[:, 2] - raw[:, 0]).mean():.1f}",
                      soft_to_loud_db=f"{(done[:, 2] - done[:, 0]).mean():.1f}",
                      largest_step_without_correction_db=f"{step(raw):.1f}", largest_step_db=f"{step(done):.1f}",
                      spectral_centre_soft_hz=mean(0), spectral_centre_medium_hz=mean(1), spectral_centre_loud_hz=mean(2))


def write(name, rows):
    with (HERE / name).open("w", newline="") as file:
        out = csv.DictWriter(file, rows[0], lineterminator="\n")
        out.writeheader()
        out.writerows(rows)


def pieces(out):
    spec = importlib.util.spec_from_file_location("passages", HERE.parent / "I-077/measure.py")
    passages = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(passages)
    listing = subprocess.run([OLD, "list"], check=True, capture_output=True, text=True).stdout.splitlines()
    bases = {r[0]: [int(x) for x in r[2:5]] for r in (line.split("\t") for line in listing)}
    for version in ("old", "new"):
        (out / version).mkdir(parents=True, exist_ok=True)
    for name, _, _ in instruments():
        notes, end = passages.passage(name, *bases[name])
        lines = [x for t, length, k, v in notes for x in (f"{t + .05:.4f} on {k} {v}", f"{t + .05 + length:.4f} off {k}")]
        script = out / f"{name}.txt"
        script.write_text("\n".join([*lines, f"{end} end"]) + "\n")
        for version, program in (("old", OLD), ("new", NEW)):
            subprocess.run([program, name, script, out / version / f"{name}.wav"], check=True, stdout=subprocess.DEVNULL)


if __name__ == "__main__":
    if sys.argv[1:2] == ["pieces"]:
        pieces(Path(sys.argv[2]).resolve())
    else:
        with tempfile.TemporaryDirectory() as folder, ThreadPoolExecutor(3) as pool:
            results = list(pool.map(lambda r: one(r, Path(folder)), instruments()))
        write("keys.csv", [k for keys, _ in results for k in keys])
        write("instruments.csv", [row for _, row in results])
