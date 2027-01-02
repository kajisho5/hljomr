"""Join the grid of one instrument into a row of ways of blowing. Needs NumPy.

usage: join.py GRID.txt BREAKS FAIL RISE
GRID.txt is the output of "keisan-wind NAME route --like EX/NAME.txt", built with search.patch: key, grip, air, tune,
level, share of wrong notes, rise in ms, distance from the example in dB. BREAKS are the first keys of the
fingering ranges in makes.rs, such as 50,69,84,91. FAIL and RISE: 25 .2 (rise-2), 25 .3 (rise-3), 30 .5 (rise-5).
"""
import sys

import numpy as np

grid, breaks, fail, slow = sys.argv[1], {int(k) for k in sys.argv[2].split(",")}, float(sys.argv[3]), float(sys.argv[4])
keys = {}
for line in open(grid):
    words = line.split()
    if len(words) == 8 and words[0].isdigit():
        keys.setdefault(int(words[0]), []).append([float(w) for w in words[1:]])
order = sorted(keys)
table = [np.array(keys[k]) for k in order]
cost = [fail * t[:, 4] + slow * np.maximum(t[:, 5], 12) + t[:, 6] for t in table]
total, trail = cost[0], []
for key, last, now, own in zip(order[1:], table, table[1:], cost[1:]):
    jump = abs(np.log2(now[:, None, :2] / last[None, :, :2])).sum(2) * (.5 if key in breaks else 2)
    trail.append((jump + total).argmin(1))
    total = (jump + total).min(1) + own
at = int(total.argmin())
way = [at]
for back in reversed(trail):
    at = int(back[at])
    way.append(at)
for key, t, i in zip(order, table, reversed(way)):
    print(key, *np.round(1000 * np.log2(t[i, :4])).astype(int))
