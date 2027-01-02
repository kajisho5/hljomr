"""Join three tables of ways of blowing into one: for each key the one with the fewest wrong notes.

usage: choose.py FOLDER > skills.rs
FOLDER holds A.rs (I-093), B.rs (new search, 48 tries) and C.rs (110 tries), three versions of shared/keisan-wind/src/skills.rs,
and for each of them A-NAME.csv, B-NAME.csv, C-NAME.csv, the output of "keisan-wind NAME hear 12" built with that table.
B is kept unless another has at least two wrong notes less. Python standard library only.
"""
import csv
import re
import sys
from pathlib import Path

from measure import CHANGED

folder = Path(sys.argv[1])
tables = {v: (folder / f"{v}.rs").read_text() for v in "ABC"}
result = tables["B"]
for name in CHANGED:
    line = {v: re.search(rf'    \("{name}", (\d+), &\[(.*?)\]\),\n', tables[v], re.S) for v in "ABC"}
    low = int(line["B"][1])
    ways = {v: re.findall(r"\[[^\[\]]*\]", line[v][2]) for v in "ABC"}
    right = {v: {int(r["key"]): int(r["right"]) for r in csv.DictReader((folder / f"{v}-{name}.csv").open())} for v in "ABC"}
    assert all(int(line[v][1]) == low and len(ways[v]) == len(ways["B"]) == len(right[v]) for v in "ABC"), name
    chosen = []
    for i in range(len(ways["B"])):
        best = "B"
        for v in "CA":
            if right[v][low + i] >= right[best][low + i] + 2:
                best = v
        chosen.append(ways[best][i])
    result = result.replace(line["B"][0], f'    ("{name}", {low}, &[{", ".join(chosen)}]),\n')
sys.stdout.write(result)
