from measure11 import *
from motion import band, span
import csv
import shutil

r = []
for k, t in [(67, "R233"), (68, "R251"), (60, "Touch"), (68, "Chord")] + [
    (k, "76") for k in [67, 68, 69, 60, 65, 71, 57]
]:
    for n in ["Pt", "Body", "Motion", "Mechanical", "Radiation", "Full"]:
        y = read(n, k, t)
        r.append(
            dict(
                key=k,
                event=t,
                model=n,
                **{f"H{h}": band(y, k, h) for h in range(2, 8)},
                span=span(y, int(t[1:])) if t.startswith("R") else "",
            )
        )
dump(dest / "Paths.csv", r)
for v in r[:12]:
    print(v["key"], v["model"], *[round(v[q], 2) for q in ["H4", "H5", "H6", "span"]])
for f in ["control-train", "control-test", "partials-train", "partials-test"]:
    shutil.copyfile(o / "ref" / (f + ".csv"), dest / (f + ".csv"))

allkeys = train + held + unseen
v = rows(["Motion", "Full"], allkeys)
assert len(v) == 4 * 29
dump(dest / "Keys29.csv", v)
for keys in [train, held, unseen, held + unseen, allkeys, [68]]:
    print(len(keys), "H3 worst,avg worst,late MAE,body hf MAE, lr MAE, three MAE")
    for n in ["Pt", "Body", "Motion", "Full"]:
        a = np.array(
            [
                [
                    q[z]
                    for z in [
                        "worst",
                        "avgWorst",
                        "H1",
                        "H2",
                        "H3",
                        "H4",
                        "body_hf",
                        "lr",
                        "three",
                    ]
                ]
                for q in v
                if q["key"] in keys and q["name"] == n
            ]
        )
        if n == "Pt":
            ref = a
        err = np.mean(abs(a - ref), 0)
        print(n, *np.round([*a.mean(0)[:2], np.mean(err[2:6]), *err[6:]], 2))
controls = {
    (int(q["key"]), int(q["gap"])): q
    for f in ["control-train", "control-test"]
    for q in csv.DictReader((dest / (f + ".csv")).open(encoding="utf-8-sig"))
}
rr = []
for split in [TRAIN, TEST]:
    r = repeats(["Motion", "Full"], split)
    assert len(r) == len(split) * 4
    for q in r:
        if q["name"] == "Pt":
            ctrl = controls[(q["key"], q["gap"])]
            q.update(
                resid_dB=float(ctrl["resid_dB"]),
                pred_span_dB=float(ctrl["timed_span_dB"]),
            )
        rr.append(
            {
                i: q[i]
                for i in [
                    "key",
                    "gap",
                    "name",
                    "resid_dB",
                    "real_span_dB",
                    "pred_span_dB",
                ]
            }
        )
    for n in ["Pt", "Body", "Motion", "Full"]:
        b = np.array(
            [
                [v["resid_dB"], v["real_span_dB"], v["pred_span_dB"]]
                for v in r
                if v["name"] == n
            ]
        )
        print(n, np.round(b.mean(0), 2))
dump(dest / "Repeats10.csv", rr)
