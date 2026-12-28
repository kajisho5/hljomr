"""Regenerate the error table with Python's standard library."""
import csv
from pathlib import Path
from statistics import mean, median
import sys

root = Path(__file__).resolve().parent

def load(path):
    with (root / path).open() as f:
        return list(csv.DictReader(f))

def index(table):
    by_key = {(x["source"],int(x["key"]),int(x["v"])):x for x in table}
    assert len(table) == len(by_key)
    return by_key

tones = index(load("tones.csv"))
opposite = index(load("opposite.csv"))
mics = index(load("mics.csv"))
all_keys = index(load("../deadline/tones.csv")+load("all.csv"))
assert len(tones)==63*4 and len(opposite)==63 and len(mics)==48 and len(all_keys)==88*5
shared = "upper h2 h3_6 attack body late tail".split()
columns = shared + "fund200 fund440 fund880 second440 center880".split()
out = csv.writer(sys.stdout,lineterminator="\n")
out.writerow(["group","v","n","source",*columns])

def compare(group, data, ref, lo, hi, v, model, skip=lambda k,u:False):
    keys = [(k,u) for s,k,u in data if s==model and lo<=k<=hi and
            (not v or v==u) and not skip(k,u)]
    target = "opposite" if ref is opposite else "Iowa"
    assert keys
    def error(c):
        if data is all_keys and c not in shared:
            return ""
        return round(mean(abs(float(ref[target,k,u][c])-float(data[model,k,u][c]))
                          for k,u in keys),3)
    out.writerow([group,v,len(keys),model,*map(error,columns)])

for v in (0,115,76,38):
    for name,lo,hi in [("all",21,108),("bass",21,47),("mid",48,83),("high",84,108),
                       ("top",96,108),("mid+high",48,108)]:
        for s in ("400","first","450"):
            if lo<48:
                if s!="first":
                    compare(name,all_keys,all_keys,lo,hi,v,s)
            else:
                compare(name,tones,tones,lo,hi,v,s)
    for s in ("400","450"):
        compare("opposite",tones,opposite,48,108,v,s)
        compare("opposite-high",tones,opposite,84,108,v,s)
        # Identical mf/ff Gb7 files in this library. The uppermost pp
        # reference also lacks a clear peak around the second partial.
        compare("sensitivity",tones,tones,84,108,v,s,
                lambda k,u:(k,u) in [(102,76),(108,38)])
        if v!=76:
            compare("duet",mics,tones,48,108,v,s)
            compare("duet-high",mics,tones,84,108,v,s)

runs=load("timing.csv")
for version in ("old","rows"):
    group=[x for x in runs if x["variant"]==version]
    assert len(group)==6
    print(version,{c:round(median(float(x[c]) for x in group),5)
          for c in group[0] if c not in ("round","variant")},file=sys.stderr)
