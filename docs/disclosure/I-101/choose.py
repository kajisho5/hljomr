"""Choose one way of blowing for each key from the candidates in candidates.csv. Python standard library only.

usage: choose.py > rows.txt          the seven rows of shared/keisan-wind/src/skills.rs
       choose.py check SKILLS.rs     compare them with the table in use

candidates.csv has five candidates for each key. "old" is the way of I-099. "listen" comes from the search of
I-099 with a term for slow starts. "rise-2", "rise-3" and "rise-5" come from a grid of 132 ways for each key
(search.patch), joined by join.py, with 0.2, 0.3 and 0.5 points for each millisecond.
Wrong notes are counted with the noises 0 to 23 and 100 to 123, 192 notes for each key and start.
rise_ms is the time to half the level with the hard tongue, the median of the right notes with the noises 0 to 23.
"""
import csv
import re
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
ORDER = ("old", "listen", "rise-2", "rise-3", "rise-5")
TOUCHES = ("breath", "soft", "hard")
VALUES = ("grip", "air", "tune", "level")
RESCUE = 29  # notes of 576, 5 %: a candidate that saves this many may start later or fail more often with one start
NEIGHBOUR = .5  # points for each dB between the partials of neighbouring keys


def mean(values):
    values = list(values)
    return sum(values) / len(values)


def late(r):
    return float(r["rise_ms"] or 200)  # empty: no right note with the hard tongue


def choose(keys):
    """keys: {key: {candidate: row}}. Returns {key: candidate}."""
    def cost(rows, c):
        r = rows[c]
        more = [int(r[f"wrong_{t}"]) - int(rows["old"][f"wrong_{t}"]) for t in TOUCHES]
        if sum(more) > -RESCUE and (max(more) > 0 or late(r) > late(rows["old"])):
            return None  # more wrong notes with one of the starts, or a slower start
        return sum(int(r[f"wrong_{t}"]) for t in TOUCHES) / 14 + float(r["off_db"]) + late(r) / 6

    def partials(r):
        return [max(float(v), -40) for v in r["partials_db"].split()]

    best, trail = None, []
    for key in sorted(keys):
        now = {c: cost(keys[key], c) for c in ORDER}
        sound = {c: partials(keys[key][c]) for c in ORDER if now[c] is not None}
        if best is None:
            best = {c: now[c] for c in sound}
        else:
            step = {c: min((best[b] + NEIGHBOUR * mean(abs(x - y) for x, y in zip(last[b], sound[c])), i, b)
                           for i, b in enumerate(ORDER) if b in best) for c in sound}
            trail.append({c: step[c][2] for c in sound})
            best = {c: step[c][0] + now[c] for c in sound}
        last = sound
    at = min(best, key=best.get)
    way = [at]
    for back in reversed(trail):
        at = back[at]
        way.append(at)
    return dict(zip(sorted(keys), reversed(way)))


def read():
    table = {}
    with (HERE / "candidates.csv").open() as file:
        for r in csv.DictReader(file):
            table.setdefault(r["instrument"], {}).setdefault(int(r["key"]), {})[r["candidate"]] = r
    return table


def main():
    rows = {}
    for name, keys in read().items():
        way = choose(keys)
        values = ["[" + ", ".join(keys[k][c][v] for v in VALUES) + "]" for k, c in way.items()]
        rows[name] = (min(keys), values)
    if sys.argv[1:2] == ["check"]:
        text = Path(sys.argv[2]).read_text()
        for name, (low, values) in rows.items():
            found = re.search(rf'\("{name}", (\d+), &\[(.*?)\]\)', text, re.S)
            assert int(found[1]) == low and re.findall(r"\[[^\[\]]*\]", found[2] + "]") == values, name
        print(f"{sum(len(v) for _, v in rows.values())} keys match")
    else:
        for name, (low, values) in rows.items():
            print(f'    ("{name}", {low}, &[{", ".join(values)}]),')


if __name__ == "__main__":
    main()
