from run import *
from dips import dips
from levels import measure
from ref.restrike import TRAIN, TEST, analyze, dump


def rows(names, keys, t="76"):
    out = []
    for k in keys:
        for n in ["Pt", "Body"] + names:
            try:
                x = read(n, k, t)
            except FileNotFoundError:
                continue
            r = measure(x, k)
            a = dips(x, k)
            z = feat(x, k, t)
            out.append(
                dict(
                    key=k,
                    name=n,
                    **r,
                    dip=a[2]["at3s"],
                    worst=a[2]["worst"],
                    end=a[2]["end"],
                    avgWorst=np.mean([d["worst"] for d in a]),
                    **{q: z[q] for q in ["body_hf", "lr", "mono", "one", "three"]},
                )
            )
    return out


def repeats(names, split):
    out = []
    for k, g in split:
        for n in ["Pt", "Body"] + names:
            try:
                r = analyze(
                    read(n, k, "R" + str(g)),
                    read(n, k, "Solo"),
                    g,
                    np.fromfile(o / "ref" / "Pt-Empty.f32", "<f4").reshape(-1, 2)
                    if n == "Pt"
                    else None,
                )
            except FileNotFoundError:
                continue
            out.append(dict(key=k, gap=g, name=n, **r))
    return out


if __name__ == "__main__":
    v = sys.argv[1]
    assert v in ("train", "held", "unseen", "one", "six", "rep", "rept")
    names = sys.argv[2:]
    rep = v.startswith("rep")
    res = (
        repeats(names, TRAIN if v == "rep" else TEST)
        if rep
        else rows(names, globals()[v] if v != "one" else [68])
    )
    if not res:
        exit()
    dump(dest / (v + ".csv"), res)
    cols = (
        [
            "resid_dB",
            "medAtkCorr",
            "real_span_dB",
            "pred_span_dB",
            "level_dB",
            "medAbsLvl_dB",
        ]
        if rep
        else [
            "H1",
            "H2",
            "H3",
            "H4",
            "dip",
            "worst",
            "end",
            "avgWorst",
            "body_hf",
            "lr",
            "one",
            "three",
        ]
    )
    print(" ".join(cols))
    for n in ["Pt", "Body"] + names:
        ys = [r for r in res if r["name"] == n]
        if not ys:
            continue
        x = np.array([[r[q] for q in cols] for r in ys])
        if n == "Pt":
            ref = x
        print(
            n,
            len(ys),
            *np.round(x.mean(0), 2),
            "mae",
            *np.round(abs(x - ref).mean(0), 2)
            if n != "Pt" and len(x) == len(ref) and len(x) > 1
            else [],
        )
        if rep:
            print(
                "  ",
                [
                    (
                        r["key"],
                        r["gap"],
                        round(float(r["resid_dB"]), 1),
                        round(float(r["real_span_dB"]), 1),
                    )
                    for r in ys
                ],
            )
