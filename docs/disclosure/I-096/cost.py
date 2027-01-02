"""Measure how long the adopted instruments take to start and to play, before and after this study.

usage: cost.py OLD     write cost.csv next to this file
OLD is a checkout of the commit that added I-091. Build shared/keisan-strike, keisan-pluck and keisan-bow in both.
Each value is the lowest of three runs of the processor time of one program, all threads added. Run it on an idle machine.
"""
import csv
import os
import subprocess
import sys
import tempfile
from pathlib import Path

from measure import KIND, NAMES, ROOT

HERE = Path(__file__).resolve().parent


def spent(program, name, score, out):
    """Processor seconds of one run."""
    before = os.times()
    subprocess.run([program, name, score, out], check=True, capture_output=True)
    after = os.times()
    return after.children_user - before.children_user


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as folder, (HERE / "cost.csv").open("w", newline="") as file:
        sheet = csv.writer(file, lineterminator="\n")
        sheet.writerow(["instrument", "start_before_s", "start_after_s", "load_before_percent", "load_after_percent"])
        empty, full, out = (Path(folder) / n for n in ("empty.txt", "full.txt", "out.wav"))
        empty.write_text("0.01 end\n")
        for name in NAMES:
            kind = KIND.get(name, "strike")
            keys = {"acoustic-guitar": 52, "oud": 50, "violin": 67, "double-bass": 36}.get(name, 60)
            low = {"bass-drum": 36, "snare-drum": 48, "floor-tom": 41, "tom-tom": 48, "taiko": 36,
                   "crash-cymbal": 49, "ride-cymbal": 51, "tam-tam": 48}.get(name, keys)
            # eight notes, 0.5 s apart, on four keys, then 2 s of decay
            full.write_text("\n".join(f"{.5 * i:.1f} on {low + i % 4} {(60, 80, 100, 70)[i % 4]}\n{.5 * i + .45:.2f} off {low + i % 4}"
                                      for i in range(8)) + "\n6 end\n")
            row = [name]
            starts, loads = [], []
            for root in (Path(sys.argv[1]).resolve(), ROOT):
                program = root / f"shared/keisan-{kind}/target/release/keisan-{kind}"
                start = min(spent(program, name, empty, out) for _ in range(3))
                whole = min(spent(program, name, full, out) for _ in range(3))
                starts.append(f"{start:.2f}")
                loads.append(f"{100 * (whole - start) / 6:.1f}")
            row += starts + loads
            print(*row, flush=True)
            sheet.writerow(row)
