#!/usr/bin/env python3
"""Find, hear and locate the HLJOMR instrument models.

    hljomr.py list [WORD]                     instruments, their keys, method and DOI
    hljomr.py play NAME OUT.wav --notes "60 64+67" [--seconds 1.0] [--force 90]
    hljomr.py play NAME OUT.wav --score FILE  lines of: SECONDS on KEY FORCE | SECONDS off KEY | SECONDS end
    hljomr.py source NAME                     files to read, commit and citation

The checkout this file is in is used, else HLJOMR_HOME, else a clone in ~/.cache/hljomr.
"""
import argparse
import csv
import os
import re
import subprocess
import sys
import tempfile
from pathlib import Path

URL = "https://github.com/kajisho5/hljomr.git"
MARK = "shared/keisan/Cargo.toml"


def home():
    for place in Path(__file__).resolve().parents:
        if (place / MARK).is_file():
            return place
    place = Path(os.environ.get("HLJOMR_HOME") or Path.home() / ".cache/hljomr")
    if not (place / MARK).is_file():
        print(f"Cloning {URL} to {place}", file=sys.stderr)
        subprocess.run(["git", "clone", "--quiet", "--depth", "1", URL, str(place)], check=True)
    return place


def bank(root):
    """Every instrument by folder name. The settings files and the DOI table are the source."""
    with (root / "docs/disclosure/I-073/instruments.csv").open(encoding="utf-8") as f:
        cited = {re.search(r"/instruments/([\w-]+)/", r["Source"])[1]: r for r in csv.DictReader(f)}
    rows = {}
    for name, cite in cited.items():
        file = root / "instruments" / name / "keisan.rs"
        if name == "piano":
            low, high, kind, file = 21, 108, "hammer", root / "instruments/piano/keisan-grand/engine/src/grand.rs"
        else:
            text = file.read_text(encoding="utf-8")
            low, high = map(int, re.search(r"\bkeys: \((\d+), (\d+)\)", text).groups())
            kind = re.search(r"\.\.(pluck|strike|cycle|koto)\(", text)[1]
        rows[name] = {"low": low, "high": high, "kind": kind, "file": file, "cite": cite}
    return rows


def render(root, name):
    """Build the program that writes WAV files, and give its command up to the score."""
    folder, package = ("instruments/piano/keisan-grand", ["-p", "grand-engine"]) if name == "piano" else ("shared/keisan", [])
    target = root / folder / "target"  # said outright, so that a shared Cargo folder set elsewhere does not move it
    subprocess.run(["cargo", "build", "--quiet", "--release", "--locked", "--target-dir", str(target), *package], cwd=root / folder, check=True)
    program = target / "release" / ("render.exe" if os.name == "nt" else "render")
    return [str(program)] if name == "piano" else [str(program), name]


def score(notes, seconds, force):
    lines, at = [], 0.0
    for together in notes.split():
        keys = [int(k) for k in together.split("+")]
        lines += [f"{at:.3f} on {k} {force}" for k in keys] + [f"{at + seconds * 0.95:.3f} off {k}" for k in keys]
        at += seconds
    return "\n".join([*lines, f"{at + 1.5:.3f} end"]) + "\n"


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    does = p.add_subparsers(dest="do", required=True)
    does.add_parser("list").add_argument("word", nargs="?", default="")
    does.add_parser("source").add_argument("name")
    play = does.add_parser("play")
    play.add_argument("name")
    play.add_argument("out", type=Path)
    given = play.add_mutually_exclusive_group(required=True)
    given.add_argument("--notes")
    given.add_argument("--score", type=Path)
    play.add_argument("--seconds", type=float, default=1.0)
    play.add_argument("--force", type=int, choices=range(1, 128), metavar="1-127", default=90)
    a = p.parse_args()
    root = home()
    rows = bank(root)

    if a.do == "list":
        for name, r in sorted(rows.items()):
            if a.word.lower() in f"{name} {r['cite']['Instrument'].lower()}":
                print(f"{name}\tkeys {r['low']}-{r['high']}\t{r['kind']}\tdoi:{r['cite']['Individual DOI']}")
        return
    if a.name not in rows:
        near = [n for n in rows if a.name.lower() in n or n in a.name.lower()]
        sys.exit(f"No instrument named {a.name}. " + (f"Did you mean: {', '.join(near)}" if near else "See: hljomr.py list"))
    r = rows[a.name]

    if a.do == "source":
        commit = subprocess.run(["git", "-C", str(root), "rev-parse", "HEAD"], capture_output=True, text=True, check=True).stdout.strip()
        own = {"piano": "instruments/piano/keisan-grand/engine/src", "koto": "instruments/koto/keisan-koto/engine/src"}
        engine = root / own.get(a.name, "shared/keisan/src")
        print(f"model\t{r['file']}\nengine\t{engine}\ndesign\t{root / 'instruments' / a.name}\n"
              f"commit\thttps://github.com/kajisho5/hljomr/tree/{commit}\n"
              f"cite this code by the commit above\narchived earlier model of this instrument\t{r['cite']['Citation']}")
        return

    text = a.score.read_text(encoding="utf-8") if a.score else score(a.notes, a.seconds, a.force)
    wrong = sorted({int(w[2]) for w in map(str.split, text.splitlines()) if len(w) > 2 and w[1] == "on" and not r["low"] <= int(w[2]) <= r["high"]})
    if wrong:
        sys.exit(f"{a.name} plays keys {r['low']} to {r['high']}. Outside: {wrong}")
    with tempfile.TemporaryDirectory() as folder:
        file = Path(folder) / "score.txt"
        file.write_text(text, encoding="utf-8")
        subprocess.run([*render(root, a.name), str(file), str(a.out.resolve())], check=True)
    print(a.out.resolve())


if __name__ == "__main__":
    main()
