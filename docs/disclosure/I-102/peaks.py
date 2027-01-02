"""Peak of one note of every instrument whose level changed in this study, for the check of the plugins.

usage: peaks.py OLD NEW peaks.csv

OLD and NEW are built programs "render" of shared/keisan. The note is the one the plugin check plays: the base
key, strength 100, from 0.1 to 1.1 s of 2 s. The old program must give the peaks published for the plugins.
Only then do the peaks of the new program stand for what the changed plugins have to give in another host.
"""
import array
import csv
import subprocess
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]


def table(path):
    return {r["instrument"]: r for r in csv.DictReader((ROOT / path).open(encoding="utf-8"))}


def main(old, new, out):
    base = {n: r["base_key"] for n, r in table("docs/disclosure/I-077/instruments.csv").items()}
    published = {n: float(r["host_peak"]) for study in ("I-079", "I-083", "I-096") for n, r in table(f"docs/disclosure/{study}/builds.csv").items()}

    def peak(program, name):
        with tempfile.TemporaryDirectory() as folder:
            score, wav = Path(folder) / "one.txt", Path(folder) / "one.wav"
            score.write_text(f"0.1 on {base[name]} 100\n1.1 off {base[name]}\n2 end\n")
            subprocess.run([program, name, score, wav], check=True, capture_output=True)
            data = wav.read_bytes()
        return max(map(abs, array.array("f", data[data.index(b"data") + 8:])))

    names = sorted(n for n in published if n != "piano")
    with ThreadPoolExecutor(4) as pool:
        both = list(pool.map(lambda n: (peak(old, n), peak(new, n)), names))
    wrong = [(n, a, published[n]) for n, (a, _) in zip(names, both) if abs(a - published[n]) > .0005]
    if wrong:
        raise SystemExit(f"the old program does not give the published peaks: {wrong}")
    with open(out, "w", newline="") as file:
        rows = csv.writer(file, lineterminator="\n")
        rows.writerow(["instrument", "peak_before", "host_peak"])
        rows.writerows([n, f"{a:.4f}", f"{b:.4f}"] for n, (a, b) in zip(names, both) if a != b)


if __name__ == "__main__":
    main(*sys.argv[1:])
