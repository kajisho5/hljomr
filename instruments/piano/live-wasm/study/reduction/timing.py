"""Paired timings for the same 25 combinations, not 25 different recordings."""
import csv
from pathlib import Path
from statistics import mean,median

for path in sorted(Path(__file__).parent.glob("s[pi]*[0-9d].csv")):
    if not path.name.startswith(('simd','speed')):continue
    with path.open() as f:
        pairs={(int(r['id']),r['model']):r for r in csv.DictReader(f)}
    def series(name,col):
        return [float(pairs[i,name][col]) for i in range(726,751)]
    print(path.name)
    for name in ['before','after']:
        assert all(series(name,'mean_ms'))
        assert all(pairs[i,name]['exact']=='true' for i in range(726,751))
        print(name,*(round(op(series(name,col)),5) for op,col in [
            (mean,'mean_ms'),(median,'mean_ms'),(median,'cpu_ms'),(median,'p99_ms'),
            (sum,'over'),(min,'min_frames')]))
    ratio=[b/a for a,b in zip(series('before','mean_ms'),series('after','mean_ms'))]
    print('wins',sum(x<1 for x in ratio),'paired median ratio',round(median(ratio),4))
