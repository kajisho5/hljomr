"""Run Grand probes in a separate data directory. No user performances."""

import argparse, concurrent.futures, os, sys, tempfile
from pathlib import Path
import subprocess as sp
import numpy as np
from variants import models
from features import feat, db

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from energy import BODY as MODEL
from observe import render
from motion import setting
from ref.restrike import TRAIN, TEST

o = Path(os.environ["GRAND_DATA"]).resolve()
if Path(__file__).resolve().parent in [o, *o.parents]:
    raise ValueError("Set GRAND_DATA to a private directory outside the study")
dest = o / "results"
dest.mkdir(parents=True, exist_ok=True)
exe = Path(os.environ.get("GRAND_EXE", "grand")).resolve()
train = [55, 57, 60, 62, 64, 65, 67, 68, 69, 70, 71, 72, 76]
held = [56, 58, 59, 61, 63, 66, 73, 74]
unseen = [49, 51, 53, 54, 75, 77, 78, 80]
six = [68, 57, 60, 65, 69, 71]
gaps = [(k, g) for k in (67, 68) for g in (232, 233, 234, 250, 251, 252)]
controls = [(67, 232), (67, 233), (67, 234), (68, 251)]
paths = [(67, "R233"), (68, "R251"), (60, "Touch"), (68, "Chord")] + [
    (k, "76") for k in [67, 68, 69, 60, 65, 71, 57]
]
groups = {
    "notes": [(k, "76") for k in train + held + unseen],
    "six": [(k, "76") for k in six],
    "repeats": [(k, t) for k, g in TRAIN + TEST for t in ["Solo", f"R{g}"]],
    "gaps": [(k, t) for k, g in gaps for t in ["Solo", f"R{g}"]],
    "third": [(k, t) for k, g in controls for t in [f"Two{g}", f"R{g}"]],
    "paths": paths,
    "extra": [(68, "Repeat"), (68, "Scatter"), (60, "Lift"), (60, "Open")]
    + [(k, t) for k in [60, 68] for t in ["38", "115"]],
}
groups["all"] = sum(groups.values(), [])


def specification(n):
    flags = models[n].split("+")
    spec = setting(MODEL, **dict(v.split("=", 1) for v in flags if "=" in v))
    return spec + "".join("+" + v for v in flags if v and "=" not in v)


def read(n, k, t="76"):
    file = (o / "ref" if n == "Pt" else o) / f"{n}-{k}-{t}.f32"
    x = np.fromfile(file, "<f4").reshape(-1, 2).astype(float)
    if len(x) not in (192000, 288000) or not np.isfinite(x).all():
        raise ValueError(file)
    return x


def solve(root, n, k, t):
    stem = root / n
    cmd = [
        str(exe),
        str(stem.with_suffix(".tmp")),
        "48000",
        str(k),
        t,
        specification(n),
        "0.70",
    ]
    log = sp.check_output(cmd, text=True)
    if t.startswith("Two") and log.count("hit ") != 2:
        raise ValueError("Rebuild the renderer")
    (o / f"{n}-{k}-{t}.txt").write_text(log, encoding="utf-8")
    return stem


def pressure(stem, n, k, t, pose="seat"):
    y = render(stem, pose=pose)
    if not np.isfinite(y).all() or abs(y).max() < 1e-8:
        raise ValueError(stem)
    y.astype("<f4").tofile(o / f"{n}-{k}-{t}.f32")


def run(job):
    n, k, t = job
    with tempfile.TemporaryDirectory(dir=o) as tmp:
        stem = solve(Path(tmp), n, k, t)
        pressure(stem, n, k, t)
        if n in ("Link", "Hold") and k in six and t == "76":
            for pos in ["wide", "bench", "player", "pair"]:
                pressure(stem, n + pos, k, t, pos)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("group", choices=groups)
    parser.add_argument("names", choices=models, nargs="+")
    parser.add_argument("--workers", type=int, default=2)
    args = parser.parse_args()
    jobs = dict.fromkeys((n, k, t) for n in args.names for k, t in groups[args.group])
    with concurrent.futures.ProcessPoolExecutor(args.workers) as pool:
        list(pool.map(run, jobs))
