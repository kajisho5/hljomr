"""Merge the tables that the Keisan plugins workflow leaves in its artifacts into builds.csv.

python3 collect.py ARTIFACTS OUT.csv    ARTIFACTS holds one unpacked folder per job
"""
import csv
import sys
from pathlib import Path

rows = {}
for file in sorted(Path(sys.argv[1]).glob("keisan-*/builds-*.csv")):
    system = "windows" if "windows" in file.parent.name else "macos"
    with file.open(encoding="utf-8") as f:
        for r in csv.DictReader(f):
            rows.setdefault(r["instrument"], {"instrument": r["instrument"], "published_peak": r["published_peak"]}).update({
                f"{system}_clap_bytes": r["clap_bytes"], f"{system}_vst3_bytes": r["vst3_bytes"],
                f"{system}_volund": r["volund"], f"{system}_host_peak": r["host_peak"],
                f"{system}_difference_db": r["difference_db"], f"{system}_same_after_reset": r["same_after_reset"],
                **({"macos_au_bytes": r["au_bytes"], "macos_au_check": r["au_check"]} if system == "macos" else {})})
            if r["problem"]:
                sys.exit(f"{system} {r['instrument']}: {r['problem']}")
fields = list(max(rows.values(), key=len))
if len(rows) != 100 or any(set(r) != set(fields) for r in rows.values()):
    sys.exit("Expected 100 instruments on both systems")
with open(sys.argv[2], "w", newline="", encoding="utf-8") as f:
    sheet = csv.DictWriter(f, fields, lineterminator="\n")
    sheet.writeheader()
    sheet.writerows(rows[k] for k in sorted(rows))
total = lambda key: (min(int(r[key]) for r in rows.values()), max(int(r[key]) for r in rows.values()), sum(int(r[key]) for r in rows.values()))
for key in [k for k in fields if k.endswith("bytes")]:
    print(key, *total(key))
for system in ("windows", "macos"):
    print(system, "largest difference", max(abs(float(r[f"{system}_difference_db"])) for r in rows.values()), "dB, repeats after reset",
          sum(r[f"{system}_same_after_reset"] == "1" for r in rows.values()), "failed checks", sum(" 0 failed" not in r[f"{system}_volund"] for r in rows.values()),
          {n: sum(f"{n} passed" in r[f"{system}_volund"] for r in rows.values()) for n in (10, 11, 12)})
