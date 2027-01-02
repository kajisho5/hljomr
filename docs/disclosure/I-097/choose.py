"""Join tables of ways of blowing into one: for each key the one with the fewest wrong notes.

usage: choose.py FOLDER > skills.rs
FOLDER holds A.rs (I-093), B.rs (new search, 48 tries) and C.rs (110 tries), three versions of shared/keisan-wind/src/skills.rs,
and for each of them A-NAME.csv, B-NAME.csv, C-NAME.csv, the output of "keisan-wind NAME hear 12" built with that table.
B is kept unless another has at least two wrong notes less. Then the exceptions in LATER are applied; their files are
single rows written by "keisan-wind NAME learn TRIES FIRST_KEY --like ...". Python standard library only.
"""
import csv
import re
import sys
from pathlib import Path

from measure import CHANGED

# Instrument, first key, last key, file. These keys got another tube after the choice, or broke up in slurs.
LATER = (("contrabassoon", 22, 53, "A.rs"), ("baritone-saxophone", 50, 50, "A.rs"), ("bassoon", 74, 74, "bassoon-60.txt"),
         ("oboe-damore", 84, 85, "oboe-damore-40.txt"), ("oboe-damore", 86, 88, "oboe-damore-60.txt"))


def row(text, name):
    found = re.search(rf'    \("{name}", (\d+), &\[(.*?)\]\),\n', text, re.S)
    return found[0], int(found[1]), re.findall(r"\[[^\[\]]*\]", found[2])


def put(text, name, ways):
    old, low, _ = row(text, name)
    return text.replace(old, f'    ("{name}", {low}, &[{", ".join(ways)}]),\n')


folder = Path(sys.argv[1])
tables = {v: (folder / f"{v}.rs").read_text() for v in "ABC"}
result = tables["B"]
for name in CHANGED:
    rows = {v: row(tables[v], name) for v in "ABC"}
    low = rows["B"][1]
    ways = {v: rows[v][2] for v in "ABC"}
    right = {v: {int(r["key"]): int(r["right"]) for r in csv.DictReader((folder / f"{v}-{name}.csv").open())} for v in "ABC"}
    assert all(rows[v][1] == low and len(ways[v]) == len(ways["B"]) == len(right[v]) for v in "ABC"), name
    chosen = []
    for i in range(len(ways["B"])):
        best = "B"
        for v in "CA":
            if right[v][low + i] >= right[best][low + i] + 2:
                best = v
        chosen.append(ways[best][i])
    result = put(result, name, chosen)
for name, first, last, file in LATER:
    _, low, ways = row(result, name)
    ways[first - low:last + 1 - low] = row((folder / file).read_text(), name)[2][first - low:last + 1 - low]
    result = put(result, name, ways)
sys.stdout.write(result)
