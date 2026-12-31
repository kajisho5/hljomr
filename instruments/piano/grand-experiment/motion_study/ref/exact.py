"""Timed single strikes, new host for each onset."""

from capture import *
from concurrent.futures import ProcessPoolExecutor


def time_one(item):
    k, ti = item
    return capture(f"{k}-T{ti}", k, [ti])


if __name__ == "__main__":
    all_tags = list(
        dict.fromkeys(
            (k, START + i * gap) for k, gap in TRAIN + TEST for i in range(1, HITS)
        )
    )
    with ProcessPoolExecutor(max_workers=4) as jobs:
        rows = list(jobs.map(time_one, all_tags))
    with (w / "timed.csv").open("w", newline="", encoding="utf-8-sig") as f:
        out = csv.DictWriter(f, fieldnames=rows[0].keys())
        out.writeheader()
        out.writerows(rows)
