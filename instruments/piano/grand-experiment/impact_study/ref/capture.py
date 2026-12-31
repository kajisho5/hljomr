"""Recreate diagnostic inputs with a locally installed, licensed VST3."""

import csv
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "motion_study" / "ref"))
from host import play, taps, w

TRAIN = [(k, g) for k in [67, 68] for g in [232, 233, 234, 250, 251, 252]]
TEST = [(k, 251) for k in (60, 65, 69, 71)] + [(k, 233) for k in (57, 70, 72)]
ALL = TRAIN + TEST
extra = [(k, g) for k in (59, 62, 64, 66, 74) for g in (250, 252)]
timed = {
    (60, 251),
    (65, 251),
    (71, 251),
    (57, 233),
    (70, 233),
    (72, 233),
    (67, 233),
    (68, 251),
}


def load(path):
    x = np.fromfile(path, "<f4").reshape(192000, 2).astype(float)
    assert np.isfinite(x).all() and 0 < abs(x).max() < 1
    return x


def dump(name, rows):
    with (w / name).open("x", newline="") as f:
        wr = csv.DictWriter(f, fieldnames=list(rows[0]), lineterminator="\n")
        wr.writeheader()
        wr.writerows(rows)


if __name__ == "__main__":
    assert not any(w.iterdir()), "choose a fresh GRAND_DATA directory"
    jobs = {"Empty": (0, [])}
    for k, g in ALL + extra:
        jobs[f"{k}-Solo"] = k, [150]
        jobs[f"{k}-Two{g}"] = k, [150, 150 + g]
        jobs[f"{k}-R{g}"] = k, [150 + i * g for i in range(9)]
        if (k, g) in ALL:
            jobs[f"{k}-T{150 + 2 * g}"] = k, [150 + 2 * g]
        if (k, g) in timed:
            jobs[f"{k}-T{150 + g}"] = k, [150 + g]
    signature = None
    for tag, (k, times) in jobs.items():
        events = [(0, (176, 64, 127))]
        for t in times:
            events += taps(t / 1000, k, 76, 0.120, 64)
        events.append((3.22, (176, 64, 0)))
        x, lat, cfg = play("Pt", events, 4.0, tag)
        if signature is None:
            signature = cfg
        assert lat == 0 and cfg == signature
        with (w / f"Pt-{tag}.f32").open("xb") as f:
            x.tofile(f)
        load(w / f"Pt-{tag}.f32")
