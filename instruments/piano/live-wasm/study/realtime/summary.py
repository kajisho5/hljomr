"""Read aggregate metrics without audio or extra packages."""
import csv
from pathlib import Path
from statistics import mean, median

base = Path(__file__).parent
with (base / "reference.csv").open() as f:
    rows = {(r["source"], int(r["key"])): r for r in csv.DictReader(f) if r["layer"] == "ff"}
fields = ["cents", "upper_db", "fund_440_db", "fund_880_db"]
print("ff mean absolute errors", *fields)
for label, keys in (("fit", [84, 90, 96, 102, 108]), ("held out", [88, 94, 100, 105])):
    for source in ["200", "before", "250"]:
        print(label, source, *[
            round(mean(abs(float(rows[source, k][col]) - float(rows["Iowa", k][col]))
                       for k in keys), 2) for col in fields
        ])

with (base / "timing.csv").open() as f:
    runs = list(csv.DictReader(f))
fields = ["free_ms", "attack_ms", "p50_ms", "p99_ms", "mean_ms", "late", "cpu_ms"]
print("medians", *fields)
for variant in ("v26", "new200", "fast", "live250"):
    print(variant, *[round(median(float(r[f]) for r in runs if r["variant"] == variant), 4)
                     for f in fields])
