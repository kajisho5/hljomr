"""Read a local ZIP through the room parser. Persist only per-file statistics."""

import argparse
import csv
import json
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from functools import partial
from pathlib import Path
from zipfile import ZipFile

here = Path(__file__).resolve().parent
rate = 48000


def scan(name, *, args, meta, indices):
    with ZipFile(args.archive) as z:
        assert z.getinfo(name).file_size <= 5000000
        frames, events = json.loads(
            subprocess.check_output(
                ["node", here / "parse.cjs", args.parser], input=z.read(name)
            )
        )
    i = indices[name]
    delta = round(frames / rate - 2.5 - meta["duration"][i], 4)
    short_hits = []
    on = {}
    prev = {}
    velocities = set()
    hits = []
    repeat = short = fast = overlap = orphan = treble = pedals = 0
    for t, kind, key, v in events:
        if kind == 1:
            if key in on:
                overlap += 1
            on[key] = t
            velocities.add(v)
            hits.append(t)
            if key in prev and t - prev[key] <= 12000:
                repeat += 1
            if key in prev and t - prev[key] <= 576:
                fast += 1
            prev[key] = t
            treble += key >= 84
        elif kind == 0:
            if key in on:
                at = on.pop(key)
                if t - at < 576:
                    short += 1
                    short_hits.append((prev[key], key))
            else:
                orphan += 1
        elif kind in (120, 123):
            if kind == 123:
                for pitch, at in on.items():
                    if t - at < 576:
                        short += 1
                        short_hits.append((at, pitch))
            on.clear()
        elif kind == 64:
            pedals += 1
    left = 0
    peak = 0
    for right, t in enumerate(hits):
        while t - hits[left] >= rate:
            left += 1
        if right - left + 1 > peak:
            peak = right - left + 1
            dense = hits[left]
    info = [
        i,
        frames,
        len(hits),
        len(velocities),
        min(velocities),
        max(velocities),
        treble,
        repeat,
        short,
        overlap,
        orphan,
        pedals,
        peak,
        fast,
        delta,
    ]
    if args.player:
        if args.full:
            start, stop = 0, frames
        else:
            # Select a sub-travel gate nearest the densest second,
            # or the densest second if there are no sub-travel gates.
            t = min(
                (pair[0] for pair in short_hits),
                key=lambda x: abs(x - dense),
                default=dense,
            )
            start = max(0, t - 12000)
            stop = min(frames, t + 48000)
        selected = [(t - start, k, n, v) for t, k, n, v in events if start <= t < stop]
        if start:
            cc = {}
            for t, k, _, v in events:
                if t >= start:
                    break
                if k in (120, 121):
                    cc.clear()
                elif k in (64, 66, 67):
                    cc[k] = v
            selected = [(0, k, 0, v) for k, v in cc.items()] + selected
        end = stop - start + (0 if args.full else 1200)
        payload = (
            str(end) + "\n" + "".join(f"{t} {k} {n} {v}\n" for t, k, n, v in selected)
        ).encode()

        def render(flags):
            return (
                subprocess.check_output([args.player, *flags], input=payload)
                .decode()
                .strip()
                .split(",")
            )

        current = render([])
        if args.full:
            assert int(current[1]) == len(hits) and int(current[2]) == short
            return [i, *current]
        before = render(["--legacy"])
        return [i, start, *current, before[3], before[4], before[6]]
    return info


if __name__ == "__main__":
    ap = argparse.ArgumentParser()
    for key in ("archive", "metadata", "parser"):
        ap.add_argument(key, type=Path)
    ap.add_argument("--year", type=int, default=2013)
    ap.add_argument("--player", type=Path)
    ap.add_argument("--full", action="store_true")
    ap.add_argument("--jobs", type=int, default=3)
    ap.add_argument("--resume", type=Path)
    args = ap.parse_args()
    if args.full and not args.player:
        ap.error("full render needs --player")
    meta = json.loads(args.metadata.read_text())
    indices = {
        n: i
        for i, n in meta["midi_filename"].items()
        if int(meta["year"][i]) == args.year
    }
    with ZipFile(args.archive) as z:
        assert indices and set(indices) <= set(z.namelist())
    header = "id frames hits velocities min max treble repeats short overlap orphan pedal peak_second fast delta_s"
    if args.player:
        header = "id frames hits early lost peak peak_frame rms end_rms max_step"
        if not args.full:
            header = header.replace("id ", "id start ") + " old_lost old_peak old_rms"
    columns = header.split()
    done = set()
    if args.resume and args.resume.exists():
        with args.resume.open() as fp:
            previous = csv.DictReader(fp)
            assert previous.fieldnames == columns
            for row in previous:
                assert all(row.values()) and row["id"] in indices.values()
                done.add(row["id"])
    output = args.resume.open("a") if args.resume else sys.stdout
    writer = csv.writer(output, lineterminator="\n")
    if not done:
        writer.writerow(columns)
        output.flush()
    jobs = sorted(
        (n for n, i in indices.items() if i not in done),
        key=lambda n: meta["duration"][indices[n]],
    )
    with ThreadPoolExecutor(args.jobs) as pool:
        for row in pool.map(partial(scan, args=args, meta=meta, indices=indices), jobs):
            writer.writerow(row)
            output.flush()
