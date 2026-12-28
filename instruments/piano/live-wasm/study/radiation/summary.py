"""Summarize recorded CSV files. No audio or Python dependencies needed."""
import csv
from pathlib import Path
from statistics import mean, median

folder = Path(__file__).parent
with (folder/'spectra.csv').open() as f:
    a = {(r["source"],int(r["key"]),int(r["v"])):r for r in csv.DictReader(f)}
with (folder/'draft.csv').open() as f:
    a.update({("draft",int(r["key"]),115):r for r in csv.DictReader(f)})
def group(k):
    if k%12 in (2,7): return "D/G"
    if k%12 in (5,11): return "F/B"
    return "study"

print("velocity group range n | upper 250,300,other mic | h2 h3-6 decay880 upper_decay880 (250,300) | draft upper decay880")

for v in (115,76,38):
    for test in (["study","D/G","F/B"] if v==115 else ["study"]):
        for name,lo,hi in [('bass',21,48),('middle',49,83),('treble',84,108)]:
            keys = [k for k in range(lo,hi+1) if ('Iowa',k,v) in a and group(k)==test]
            def err(s,col='upper'):
                return round(mean(abs(float(a[s,k,v][col])-float(a['Iowa',k,v][col])) for k in keys),2)
            print(v,test,name,len(keys),
                  *[err(s) for s in ('250','300','other')],
                  *[err(s,c) for c in ('h2','h3_6','decay880','upper_decay880') for s in ('250','300')],
                  *([err('draft'),err('draft','decay880')] if test=='D/G' else []))
for k in (88,94,100,105):
    print(k,*[a[s,k,115]['upper'] for s in ('Iowa','250','300')])
if (folder/'timing.csv').exists():
    with (folder/'timing.csv').open() as f:
        runs = list(csv.DictReader(f))
    fields = 'free_ms attack_ms p50_ms p99_ms mean_ms late cpu_ms'.split()
    for variant in ['v27','new250','live300']:
        print(variant,*[round(median(float(r[c]) for r in runs if r['variant']==variant),4) for c in fields])
