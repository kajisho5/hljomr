"""Score answers.csv against the predictions written before listening. Python standard library only."""
import csv
import math
from pathlib import Path

rows = list(csv.DictReader(open(Path(__file__).with_name("answers.csv"), encoding="utf-8")))


def report(name, part):
    count = {k: sum(r["answer"] == k for r in part) for k in ("later", "earlier", "no difference", "none")}
    chosen = [r for r in part if r["answer"] in ("later", "earlier")]
    n, k = len(chosen), count["later"]
    line = f"{name}: later {k}, earlier {count['earlier']}, no difference {count['no difference']}, no answer {count['none']}"
    if n:
        chance = sum(math.comb(n, i) for i in range(k, n + 1)) / 2 ** n
        hits = [(float(r["probability"]), r["answer"] == r["predicted"]) for r in chosen]
        line += (f" | predicted right {sum(h for _, h in hits)} of {n}, expected {sum(p for p, _ in hits):.1f}"
                 f" | Brier {sum((p - h) ** 2 for p, h in hits) / n:.3f} | chance of {k} or more for later {chance:.3f}")
    print(line)


families = {"piano": lambda r: r["instrument"] == "piano",
            "plucked and bowed": lambda r: r["later"] == "I-089" and r["instrument"] != "piano",
            "struck": lambda r: r["later"] == "I-091", "magnet and clavichord": lambda r: r["later"] == "I-094"}
for name, test in families.items():
    report(name, [r for r in rows if test(r)])
report("all", rows)
report("listener sure of the instrument", [r for r in rows if r["listener_unsure_of_instrument"] == "no"])
