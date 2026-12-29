"""Record the same 528 microphone observations as experiment 1399."""

import csv
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent / "decay"))
import run

if __name__ == "__main__":
    run.wasm, run.capsule = sys.argv[1:]
    rows = [[1390 + k, k, v, 1, 1, 1, -1] for k, v in run.notes]
    out = csv.writer(sys.stdout, lineterminator="\n")
    out.writerow(
        [
            "id",
            "key",
            "v",
            "loss",
            "split",
            "gain",
            "off",
            "side",
            "upper",
            "attack",
            "body",
            "late",
            "tail",
            "rms",
            "f200",
            "f440",
            "f880",
        ]
    )
    with ThreadPoolExecutor(3) as pool:
        jobs = [("1500", 450, rows[i : i + 16]) for i in range(0, len(rows), 16)]
        for group in pool.map(run.score, jobs):
            out.writerows(group)
            sys.stdout.flush()
