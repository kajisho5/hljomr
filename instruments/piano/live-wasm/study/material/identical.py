"""Check all velocities and chords before and after an optimization."""

import json
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

root = Path(__file__).resolve().parent
chords = [
    [86, 90, 93],
    [79, 83, 86],
    [74, 81, 86],
    [83, 86, 90],
    [84, 86, 91],
    [84, 88, 91],
]


def test(rows):
    args = ["--long"] if rows[0][2][0] >= 77 else []

    def output(binary):
        return subprocess.check_output(
            ["node", root / "render.cjs", binary, *args],
            input=json.dumps(rows).encode(),
        )

    assert output(sys.argv[1]) == output(sys.argv[2]), rows
    return len(rows)


if __name__ == "__main__":
    jobs = []
    for v in (38, 76, 115):
        for group in (
            [[k] for k in range(21, 77)],
            [[k] for k in range(77, 109)],
            chords,
        ):
            jobs.extend(
                [[int(sys.argv[3]), None, keys, v, None] for keys in group[i : i + 8]]
                for i in range(0, len(group), 8)
            )
    with ThreadPoolExecutor(2) as workers:
        assert sum(workers.map(test, jobs)) == 282
    print("264 notes and 18 chords identical")
