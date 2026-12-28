"""Recompute absolute level-ratio errors from the numerical observations."""
import csv
import sys
from pathlib import Path
from statistics import mean,median

folder=Path(__file__).parent
with (folder/'tones.csv').open() as f:
    rows={(r['source'],int(r['key']),int(r['v'])):r for r in csv.DictReader(f)}
keys=[(k,v) for s,k,v in rows if s=='Iowa']
assert len(set(keys))==88
columns=['upper','h2','h3_6','decay440','decay880','upper_decay880','attack','body','late','tail','ring']
print("register,velocity,n,source,"+",".join(columns))
for name,lo,hi in [('all',21,108),('low',21,48),('middle',49,83),('high',84,108),('bottom',21,37),('top',99,108)]:
    for v in [0,115,76,38]:
        pairs=[p for p in keys if lo<=p[0]<=hi and v in (0,p[1])]
        for s in ('350','trial','400'):
            def mae(c):
                return mean(abs(float(rows['Iowa',k,u][c])-float(rows[s,k,u][c])) for k,u in pairs)
            print(name,v,len(pairs),s,*[f"{mae(c):.3f}" for c in columns],sep=',')
if (folder/'timing.csv').exists():
    with (folder/'timing.csv').open() as f:
        runs=list(csv.DictReader(f))
    for name in ['single','grouped']:
        times=[r for r in runs if r['variant']==name]
        if times:
            print(name,{c:round(median(float(r[c]) for r in times),4)
                for c in times[0] if c not in ('round','variant')},file=sys.stderr)

# Check sensitivity to the reference microphone, and the room-rendered subset.
for filename in ("room.csv", "mics.csv"):
    with (folder / filename).open() as f:
        data = list(csv.DictReader(f))
    assert len(data) == (88 if filename == "room.csv" else 24)
    for s in ("350", "400"):
        pairs = []
        for r in data:
            k, v = int(r["key"]), int(r["v"])
            if filename == "room.csv":
                pairs.append((r, rows[s,k,v]))
            elif r["source"] == s:
                pairs.append((rows["Iowa",k,v], r))
        print(filename, s, len(pairs), {
            c:round(mean(abs(float(x[c])-float(y[c])) for x,y in pairs), 3)
            for c in ("upper","attack","body","late","tail")
        }, file=sys.stderr)
    if filename == "room.csv":
        for v in (115,76,38):
            levels = [float(r["nearTailAboveFloor"]) for r in data
                      if int(r["v"]) == v and r["nearTailAboveFloor"]]
            print(v, len(levels), "within 6 dB of floor", sum(x<6 for x in levels), file=sys.stderr)
        clear = [(int(r["key"]),int(r["v"])) for r in data
                 if r["nearTailAboveFloor"] and float(r["nearTailAboveFloor"]) >= 6]
        for s in ("350", "400"):
            print("tail >=6dB", s, len(clear),
                  round(mean(abs(float(rows["Iowa",k,v]["tail"])-float(rows[s,k,v]["tail"]))
                             for k,v in clear),3), file=sys.stderr)
