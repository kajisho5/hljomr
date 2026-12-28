"""Recompute mean absolute differences and adjacent-key discontinuities."""
import csv
from pathlib import Path
from statistics import mean, median

root = Path(__file__).resolve().parent


def read(path):
    with path.open() as f:
        return list(csv.DictReader(f))


def keys(rows):
    return {(int(x["key"]), int(x["v"])): x for x in rows}


def report(label, ref, models):
    for low, high, v in [(21,108,0), (21,47,0), (48,83,0), (84,108,0),
                         (84,108,115), (103,108,115), (84,108,38)]:
        keep = [k for k in models[0] if low <= k[0] <= high and (not v or v == k[1])]
        if not keep:
            continue
        fields = []
        for col in ("upper", "attack", "body", "late", "tail"):
            a, b = [mean(abs(float(m[k][col])-float(ref[k][col])) for k in keep)
                    for m in models]
            fields.append(f"{a:.2f}/{b:.2f}")
        print(label, low, high, v, len(keep), *fields)


if __name__ == "__main__":
    print("source low high velocity n upper attack body late tail  (450/500 dB)")
    base = root.parent / "afterglow"
    ref = keys(x for x in read(root.parent/"deadline"/"tones.csv") if x["source"]=="Iowa")
    dry = [keys(read(path)) for path in (base/"all.csv", root/"all.csv")]
    assert len(ref) == 88 and ref.keys() == dry[0].keys() == dry[1].keys()
    report("sum", ref, dry)
    other = keys(read(base/"opposite.csv"))
    mics = read(root/"mics.csv")
    for placement in ("close","raised","under"):
        stereo = []
        for side in (0,1):
            pair = [keys(x for x in mics if x["source"]==str(model)
                         and x["preset"]==placement and int(x["channel"])==side)
                    for model in (450,500)]
            assert len(other)==63 and other.keys()==pair[0].keys()==pair[1].keys()
            stereo.append(pair)
            if placement == "close":
                report("LR"[side], {k: (ref if (k[0]>=60)==side else other)[k]
                                    for k in other},pair)
        for vel in (0,115):
            ks = [k for k in other if k[0]>=84 and (not vel or k[1]==vel)]
            def gap(l,r,k):
                return float(l[k]["attack"])-float(r[k]["attack"])
            print(placement,vel,len(ks),"attack L-R MAE",
                  *(round(mean(abs(gap(l,r,k)-gap(other,ref,k)) for k in ks),3)
                    for l,r in zip(*stereo)))
    for v in (38,115):
        for model in (450,500):
            a = [(abs(float(x["change_db"])),int(x["key"]))
                 for x in read(root/"neighbors.csv") if int(x["v"])==v
                 and int(x["model"])==model and 22<=int(x["key"])<=48]
            print(v,model,"bass mean and worst step",round(mean(x[0] for x in a),3),max(a))
    timings=read(root/"timing.csv")
    for version in ("old","new"):
        print(version,"medians",*[round(median(float(x[col]) for x in timings
              if x["variant"]==version),5) for col in list(timings[0])[2:]])
