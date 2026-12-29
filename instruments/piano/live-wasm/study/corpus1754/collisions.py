"""Compare isolated same-key pairs, without retaining event streams or audio."""

import argparse
import csv
import json
import subprocess
import sys
from pathlib import Path
from zipfile import ZipFile

from run import read

reader = Path(__file__).resolve().parent.parent / "maestro1751" / "parse.cjs"


def measure(pair, player):
    # Replay just the pair, preserving its timing, key, velocities and releases.
    first = pair[0][0]
    t = pair[-1][0] - first
    events = [(x - first, k, n, v) for x, k, n, v in pair]
    end = 7200 + t
    payload = (
        str(end) + "\n" + "".join(f"{x} {k} {n} {v}\n" for x, k, n, v in events)
    ).encode()

    def probe(*args):
        row = (
            subprocess.check_output([player, *args], input=payload)
            .decode()
            .strip()
            .split(",")
        )
        assert int(row[1]) == 2
        return row[4], row[6]

    return [
        t,
        "first" if pair[0][3] >= pair[-1][3] else "second",
        *probe("--previous"),
        *probe(),
    ]


def main():
    parser = argparse.ArgumentParser()
    for key in ("directory", "metadata", "parser", "player"):
        parser.add_argument(key, type=Path)
    parser.add_argument("archives", type=Path, nargs="+")
    args = parser.parse_args()
    meta = json.loads(args.metadata.read_text())
    output = csv.writer(sys.stdout, lineterminator="\n")
    output.writerow(
        [
            "id",
            "pair",
            "gap_frames",
            "stronger",
            "prior_peak",
            "prior_rms",
            "new_peak",
            "new_rms",
        ]
    )
    for file in sorted(args.archives, key=lambda f: f.stem[-4:]):
        year = int(file.stem[-4:])
        if year == 2013:
            continue
        with ZipFile(file) as z:
            for i, row in read(args.directory / f"scan-{year}.csv").items():
                if not int(row["fast"]):
                    continue
                _, events = json.loads(
                    subprocess.check_output(
                        ["node", reader, args.parser],
                        input=z.read(meta["midi_filename"][i]),
                    )
                )
                prior = {}
                num = 0
                for e in events:
                    t, kind, k, _ = e
                    if kind == 1:
                        if k in prior and t - prior[k][0][0] <= 576:
                            num += 1
                            output.writerow(
                                [i, num, *measure([*prior[k], e], args.player)]
                            )
                        prior[k] = [e]
                    elif kind == 0 and k in prior:
                        prior[k].append(e)
                assert num == int(row["fast"])


if __name__ == "__main__":
    main()
