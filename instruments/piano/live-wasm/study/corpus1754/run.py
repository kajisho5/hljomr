"""Resume selected full-length checks from local data, without staging MIDI."""

import argparse
import csv
import json
import sys
from concurrent.futures import ThreadPoolExecutor, as_completed
from pathlib import Path
from types import SimpleNamespace

from selection import flags

sys.path.insert(0, str(Path(__file__).resolve().parent.parent / "maestro1751"))
from survey import scan


def read(path):
    with path.open() as stream:
        results = list(csv.DictReader(stream))
    keyed = {r["id"]: r for r in results}
    assert len(results) == len(keyed)
    return keyed


def main():
    parser = argparse.ArgumentParser()
    for key in ("directory", "metadata", "parser", "player"):
        parser.add_argument(key, type=Path)
    parser.add_argument("archives", type=Path, nargs="+")
    parser.add_argument("--jobs", type=int, default=2)
    args = parser.parse_args()
    meta = json.loads(args.metadata.read_text())
    indices = {name: i for i, name in meta["midi_filename"].items()}
    jobs = {}
    for file in args.archives:
        year = int(file.stem.split("-")[-1])
        if year == 2013:
            continue
        a, b = (
            read(args.directory / f"{mode}-{year}.csv") for mode in ("scan", "focus")
        )
        assert a.keys() == b.keys() == {i for i, y in meta["year"].items() if y == year}
        for i, row in a.items():
            if flags(row, b[i]):
                assert i not in jobs
                jobs[i] = file
    output = args.directory / "selected.csv"
    done = read(output) if output.exists() else {}
    assert done.keys() <= jobs.keys() and all(
        all(row.values()) for row in done.values()
    )

    def measure(i):
        params = SimpleNamespace(
            parser=args.parser, player=args.player, archive=jobs[i], full=True
        )
        return scan(meta["midi_filename"][i], meta=meta, indices=indices, args=params)

    order = sorted(jobs.keys() - done.keys(), key=lambda i: (-meta["duration"][i], i))
    print("Remaining", len(order), "of", len(jobs), flush=True)
    with output.open("a") as stream, ThreadPoolExecutor(args.jobs) as pool:
        writer = csv.writer(stream, lineterminator="\n")
        if not done:
            writer.writerow(
                [
                    "id",
                    "frames",
                    "hits",
                    "early",
                    "lost",
                    "peak",
                    "peak_frame",
                    "rms",
                    "end_rms",
                    "max_step",
                ]
            )
            stream.flush()
        pending = {pool.submit(measure, i): i for i in order}
        failures = []
        for f in as_completed(pending):
            if f.exception() is not None:
                failures.append(pending[f])
                print("check failed", pending[f], repr(f.exception()), flush=True)
                continue
            writer.writerow(f.result())
            stream.flush()
        if failures:
            raise SystemExit(f"Recheck {failures}")


if __name__ == "__main__":
    main()
