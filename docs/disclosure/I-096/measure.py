"""Compare the 14 adopted instruments with the study programs and with the models they replace. Needs NumPy and ffmpeg.

usage: measure.py OLD [PIECES]     write match.csv next to this file, and keep the sound files in PIECES/old and PIECES/new
OLD is a checkout of commit 7127c85 with its shared/keisan built.
Build first: cargo build --release --locked in shared/keisan, keisan-pluck, keisan-bow and keisan-strike.
"""
import csv
import re
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
KIND = {"acoustic-guitar": "pluck", "oud": "pluck", "violin": "bow", "double-bass": "bow"}
NAMES = ["acoustic-guitar", "oud", "violin", "double-bass", "handpan", "electric-piano", "bass-drum", "snare-drum",
         "floor-tom", "tom-tom", "taiko", "crash-cymbal", "ride-cymbal", "tam-tam"]


def sound(path):
    raw = subprocess.run(["ffmpeg", "-v", "error", "-i", path, "-f", "f32le", "-ac", "2", "-"], check=True, capture_output=True).stdout
    return np.frombuffer(raw, "<f4").reshape(-1, 2).astype(float)


def loudness(path):
    text = subprocess.run(["ffmpeg", "-hide_banner", "-nostats", "-i", path, "-af", "ebur128", "-f", "null", "-"],
                          capture_output=True, text=True, check=True).stderr
    return float(re.findall(r"I:\s+(-?[\d.]+) LUFS", text)[-1])


def passage(base, top):
    """Five notes of 0.5 s, 0.6 s apart: soft, medium, medium, hard, medium."""
    lines = []
    for i, (force, step) in enumerate([(44, 0), (76, 4), (76, 7), (108, 12), (76, 5)]):
        key = min(base + step, top)
        lines += [f"{.6 * i:.2f} on {key} {force}", f"{.6 * i + .5:.2f} off {key}"]
    return "\n".join(lines + ["3 end\n"])


def one(name, keys, old, folder):
    score, files = folder / "score.txt", [folder / f"{x}.wav" for x in ("new", "study", "old")]
    score.write_text(passage(*keys))
    study = ROOT / f"shared/keisan-{KIND.get(name, 'strike')}/target/release/keisan-{KIND.get(name, 'strike')}"
    for program, path in ((ROOT / "shared/keisan/target/release/render", files[0]), (study, files[1]),
                          (old / "shared/keisan/target/release/render", files[2])):
        subprocess.run([program, name, score, path], check=True, capture_output=True)
    a, b = sound(files[0]), sound(files[1])
    gain = (a * b).sum() / (b * b).sum()
    rest = ((a - gain * b) ** 2).sum() / (a ** 2).sum()
    if len(sys.argv) > 2:
        for version, path in (("new", files[0]), ("old", files[2])):
            (Path(sys.argv[2]) / version).mkdir(parents=True, exist_ok=True)
            shutil.copy(path, Path(sys.argv[2]) / version / f"{name}.wav")
    return [name, f"{10 * np.log10(rest + 1e-20):.0f}", f"{loudness(files[2]):.1f}", f"{loudness(files[0]):.1f}", f"{abs(a).max():.3f}"]


if __name__ == "__main__":
    table = subprocess.run([ROOT / "shared/keisan/target/release/render", "list"], check=True, capture_output=True, text=True).stdout
    keys = {r[0]: (int(r[2]), int(r[4])) for r in (line.split("\t") for line in table.splitlines())}
    with tempfile.TemporaryDirectory() as folder, (HERE / "match.csv").open("w", newline="") as file:
        sheet = csv.writer(file, lineterminator="\n")
        sheet.writerow(["instrument", "difference_from_study_db", "loudness_before_lufs", "loudness_after_lufs", "peak"])
        for name in NAMES:
            row = one(name, keys[name], Path(sys.argv[1]).resolve(), Path(folder))
            print(*row)
            sheet.writerow(row)
