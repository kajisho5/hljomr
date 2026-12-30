import csv
import sys
from pathlib import Path

import numpy as np

out = Path(sys.argv[1])
rows = [
    {k: v if k == "model" else float(v) for k, v in r.items()}
    for r in csv.DictReader((out / "mechanics.csv").open())
]


def get(mode="full", sr=96000, v=76):
    return {
        int(r["key"]): r
        for r in rows
        if r["model"] == mode and r["Hz"] == sr and r["v"] == v and r["seconds"] == 1.2
    }


def vec(r, name):
    return np.array([k[name] for k in r.values()])


def save(name, header, body):
    with (out / name).open("w", newline="") as f:
        w = csv.writer(f)
        w.writerow(header.split(","))
        w.writerows(body)


assert len(rows) == 265
for n in ["max_balance_ratio", "max_felt_gain_ratio", "max_energy_increase_ratio"]:
    print(n, max(row[n] for row in rows))
print("lossless", max(vec(get("lossless", 48000, 115), "max_balance_ratio")))
print("modes per string", vec(get(), "modes_per_string"))
compare = []
for sr in [44100, 48000, 96000, 192000]:
    x = get(sr=sr)
    ref = get(sr=384000)
    for n in [
        "force_peak_N",
        "contact_ms",
        "dH1",
        "dH2",
        "dH3",
        "HF_force",
        "HF_string_early",
        "HF_plate_early",
        "rms_early",
    ]:
        d = np.abs(vec(x, n) - vec(ref, n))
        compare.append([sr, n, np.median(d), np.max(d), list(x)[int(d.argmax())]])
    if sr in [44100, 192000]:
        print([(q[1], round(q[2], 6), round(q[3], 6)) for q in compare[-9:]])
save(
    "convergence.csv",
    "Hz,quantity,median_abs_diff_vs_384k,max_abs_diff_vs_384k,worst_key",
    compare,
)
for v in [38, 76, 115]:
    x = get(v=v)
    print(
        v,
        "med",
        [
            (n, round(np.median(vec(x, n)), 3), round(x[68][n], 3))
            for n in [
                "force_peak_N",
                "contact_ms",
                "HF_force",
                "HF_string_early",
                "HF_plate_early",
                "dH1",
                "dH2",
                "dH3",
            ]
        ],
    )
for name in [
    "initial",
    "dense",
    "full",
    "slow",
    "light",
    "softer",
    "locked",
    "vertical",
]:
    r = get(name)
    print(
        name,
        [
            (k, *[round(r[k][n], 2) for n in ["dH1", "dH2", "dH3", "HF_plate_early"]])
            for k in [68, 71]
        ],
    )
w = []
for k, r in get().items():
    early = get(v=38)[k]
    loud = get(v=115)[k]
    change = [
        loud[n] - early[n]
        for n in ["HF_force", "HF_string_early", "HF_plate_early", "HF_plate_late"]
    ]
    w.append(
        [
            k,
            *change,
            r["dH1"],
            r["dH2"],
            r["dH3"],
            get("initial")[k]["dH1"],
            get("dense")[k]["dH1"],
            r["max_horizontal_ratio"],
        ]
    )
save(
    "keys.csv",
    "midi,dHF_force_v115_v38,dHF_string_v115_v38,dHF_plate_v115_v38,dHF_plate_late_v115_v38,dH1_v76,dH2_v76,dH3_v76,dH1_initial_v76,dH1_dense_v76,max_horizontal_frac_v76",
    w,
)
print("v delta median <=76", np.median(np.array(w)[:14, 1:5], axis=0))
