"""Regression bounds for the rendered output of EXP1761. Uses the standard library."""
import csv
import math
import sys
from statistics import mean

TIMES = (0, 80, 350, 750)
KEYS = [*range(77, 109), 60, 71]
VELOCITIES = (38, 76, 115)


def read(filename):
    table = {}
    with open(filename, newline='') as f:
        for row in csv.DictReader(f):
            case = (int(row.pop('key')), int(row.pop('v')))
            assert case not in table
            table[case] = {k: float(v) for k, v in row.items()}
            assert all(map(math.isfinite, table[case].values()))
    assert set(table) == {(k, v) for k in KEYS for v in VELOCITIES}
    return table


def step(table, v, t):
    col = f'p2_dbc_{t}'
    return mean(abs(table[k, v][col] - table[k - 1, v][col]) for k in range(84, 92))


def verify(before, after):
    def delta(key, col, v=76):
        return after[key, v][col] - before[key, v][col]

    assert -5 < delta(85, 'p2_dbc_80') < -2
    assert 5 < delta(87, 'p2_dbc_80') < 11
    assert 10 < delta(86, 'p2_dbc_80') < 17
    assert delta(85, 'p2_dbc_350') < delta(85, 'p2_dbc_80')
    assert delta(87, 'p2_dbc_350') > delta(87, 'p2_dbc_80')
    for v in VELOCITIES:
        for k in (60, 71):
            assert max(abs(delta(k, c, v)) for c in after[k, v]) <= .02
        for k in range(83, 92):
            assert max(abs(delta(k, f'fund_db_{t}', v)) for t in TIMES) <= .02
        for t in TIMES:
            a, b = (step(table, v, t) for table in (before, after))
            print(f'v={v:3}  t={t:3} ms  {a:.2f} -> {b:.2f} dB')
            # Small late differences in a very weak partial are less robust.
            assert b < a if t != 750 else b <= a + .1
    for k in (98, 99, 101):
        assert -2.2 < delta(k, 'fund_db_0') < -1.
        assert abs(delta(k, 'fund_db_750')) <= .05


if __name__ == '__main__':
    old, new = sys.argv[1:] or ('before.csv', 'after.csv')
    verify(read(old), read(new))
