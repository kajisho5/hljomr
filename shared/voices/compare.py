"""Independent CLI checks at equal pitch and on both sides of the reference."""
import csv
import subprocess
import sys

import numpy as np

from measure import measure


def run(binary):
    out = csv.writer(sys.stdout, lineterminator="\n")
    out.writerow("slug,code,model,condition,midi,touch,peak,rms_dbfs,offset,tail_dbfs,centroid_hz,fundamental_cents,nearest_brass,abs_cosine".split(","))
    brass = {}
    rows = []
    errors = []
    listing = subprocess.check_output([binary, "list"], text=True).splitlines()
    if len(listing) != 98:
        raise ValueError("incomplete list")
    for line in listing:
        name, code, family, ref = line.split()
        for test, note in [("down", int(ref)-3), ("up", int(ref)+4), ("same", 60)]:
            x = np.frombuffer(subprocess.check_output([binary, name, str(note), "0.61"]),
                              "<f4").astype(float)
            if len(x) != 96000:
                raise ValueError(f"incorrect duration: {name}")
            try:
                metrics = measure(x, 48000, note, family)
            except ValueError as error:
                errors.append(f"{name}/{note}: {error}")
                continue
            if test == "same" and family == "lip":
                brass[name] = x / np.linalg.norm(x)
            rows.append([name, code, family, test, note, 0.61] + metrics)
    for row in rows:
        name = row[0]
        if row[3] == "same" and name in brass:
            value, neighbour = max((abs(x @ brass[name]), key)
                                   for key, x in brass.items() if key != name)
            if value >= .999:
                errors.append(f"similar C4: {name}/{neighbour} {value:.6f}")
            row.extend([neighbour, f"{value:.6f}"])
        else:
            row.extend(["", ""])
        out.writerow(row)
    if errors:
        sys.exit("\n".join(errors))
    print(f"{len(rows)} clips, {len(brass)} brass voices", file=sys.stderr)


if __name__ == "__main__":
    run(sys.argv[1])
