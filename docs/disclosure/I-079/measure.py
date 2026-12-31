#!/usr/bin/env python3
"""Play every window with the sound of its own engine and hash what was drawn. measure.py FILM OUTPUT_FOLDER"""
import csv, hashlib, re, subprocess, sys, tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

film, out = Path(sys.argv[1]).resolve(), Path(sys.argv[2])
root = Path(__file__).resolve().parents[3]
names = sorted(p.stem for p in (root / "shared/keisan/window/pictures").glob("*.svg"))


def play(name):
    with tempfile.TemporaryDirectory() as folder:
        said = subprocess.run([film, name, folder, "--seconds", "3.2", "--every", "8"], check=True, capture_output=True, text=True).stdout
        frames, sound = ((Path(folder) / file).read_bytes() for file in ("frames.rgb", "sound.f32"))
    size = 720 * 400 * 3
    different = len({hashlib.sha256(frames[i:i + size]).digest() for i in range(0, len(frames), size)})
    tiles = re.search(r"平均 (\d+) 枚", said).group(1)
    return [name, len(frames) // size, different, tiles, hashlib.sha256(frames).hexdigest(), hashlib.sha256(sound).hexdigest()]


with ThreadPoolExecutor(3) as pool:
    rows = list(pool.map(play, names))
out.mkdir(parents=True, exist_ok=True)
with open(out / "windows.csv", "w", newline="", encoding="utf-8") as file:
    table = csv.writer(file, lineterminator="\n")
    table.writerow(["instrument", "frames_kept", "different_frames", "mean_tiles_painted", "frames_sha256", "sound_sha256"])
    table.writerows(rows)
print(len(rows), "windows,", min(row[2] for row in rows), "or more different frames in each")
