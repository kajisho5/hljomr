"""Compute full and truncated bridge loads from the offline modal projections."""

import csv
import io
import subprocess
import sys
from pathlib import Path

import numpy as np

ROOT = Path(__file__).resolve().parent
JOBS = [
    "iso-48",
    "bare-48",
    "ribs-48",
    "full-24",
    "full-36",
    "full-48",
    "full-60",
    "full-72",
    "full-84",
]


def measure(exe, folder):
    sweep = []
    with (
        (ROOT / "loads.csv").open("w") as dst,
        (ROOT / "density.csv").open("w") as counts,
    ):
        table = csv.writer(dst, lineterminator="\n")
        density = csv.writer(counts, lineterminator="\n")
        density.writerow(
            [
                "case",
                "first_hz",
                "below_500",
                "below_1000",
                "below_2000",
                "below_5000",
                "below_10000",
                "below_12000",
                "total",
            ]
        )
        for job in JOBS:
            modes = np.load(folder / (job + ".npy"))
            hz = modes[:, 0]
            density.writerow(
                [
                    job,
                    round(hz[0], 6),
                    *[
                        int((hz <= f).sum())
                        for f in [500, 1000, 2000, 5000, 10000, 12000]
                    ],
                    len(hz),
                ]
            )
            cases = [(job, modes)]
            if job == JOBS[-1]:
                cases.extend(
                    [
                        ("first64", modes[:64]),
                        ("below10k", modes[hz <= 10000]),
                        ("grouped", modes),
                        ("guard", modes),
                    ]
                )
            for label, bank in cases:
                data = subprocess.check_output(
                    [exe, label if label in ("grouped", "guard") else "probe"],
                    input=bank.astype("<f8", copy=False).tobytes(),
                )
                rows = csv.reader(io.StringIO(data.decode()))
                columns = next(rows)
                if label == JOBS[0]:
                    table.writerow(["case", *columns])
                table.writerows([label, *row] for row in rows)
                if label in ("full-84", "grouped", "below10k", "guard"):
                    data = subprocess.check_output(
                        [
                            exe,
                            label if label in ("grouped", "guard") else "probe",
                            "sweep",
                        ],
                        input=bank.astype("<f8", copy=False).tobytes(),
                    )
                    rows = csv.reader(io.StringIO(data.decode()))
                    next(rows)
                    sweep.append(list(rows))
    with (ROOT / "sweep.csv").open("w") as dst:
        table = csv.writer(dst, lineterminator="\n")
        table.writerow(
            [
                "hz",
                "re",
                "im",
                "cut_re",
                "cut_im",
                "grouped_re",
                "grouped_im",
                "guard_re",
                "guard_im",
            ]
        )
        for a, b, c, d in zip(*sweep, strict=True):
            assert a[0] == b[0] == c[0] == d[0]
            table.writerow([*a, *b[1:], *c[1:], *d[1:]])


if __name__ == "__main__":
    measure(sys.argv[1], Path(sys.argv[2]))
