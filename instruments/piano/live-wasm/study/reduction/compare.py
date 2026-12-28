"""EXP801. Never score against a proxy or the excluded recordings."""
from infer import reliable
from probes import by_note,rows,root,sys,csv,np,cols
ref=reliable()
estimates={(int(x['key']),int(x['v'])):x for x in rows('estimates.csv') if x['kind']=='estimate'}
assert len(ref)==255 and len(estimates)==9 and ref.keys().isdisjoint(estimates)
with (root/'comparison.csv').open('w') as f:
    w=csv.writer(f,lineterminator='\n')
    w.writerow(['side','source','first','last','v','n',*cols])
    for side in ['primary','opposite']:
        def channels(name):
            return {(int(x['key']),int(x['v'])):x for x in rows(name+'.csv')
                    if x['side']==('L' if ((int(x['key'])<60)==(side=='primary')) else 'R')}
        recorded=channels('ref')
        for name in ('mic500','mic800','half','mic801'):
            m=channels(name)
            assert len(m)==264 and set(m)==ref.keys()|estimates.keys()
            if side=='primary':
                print(name, 'non-monotone', [k for k in range(21,109)
                         if not float(m[k,38]['rms'])<float(m[k,76]['rms'])<float(m[k,115]['rms'])])
            for lo,hi in [(21,108),(21,28),(21,44),(45,59),(60,76),(77,94),(95,108)]:
                for v in [0,38,76,115]:
                    keys=[p for p in ref if lo<=p[0]<=hi and v in (0,p[1])]
                    err=np.array([[float(m[p][c])-float(recorded[p][c]) for c in cols] for p in keys])
                    w.writerow([side,name,lo,hi,v,len(keys),*np.round(abs(err).mean(0),4)])
with (root/'targets.csv').open('w') as f:
    w=csv.writer(f,lineterminator='\n')
    w.writerow('key v status measured_upper estimate_upper model800 model801'.split())
    m=by_note('mic800.csv')
    b=by_note('mic801.csv')
    for p in sorted(m):
        reason='observed'
        if p not in ref:
            reason='missing' if p in ((21,38),(21,76),(22,76)) else 'duplicate' if p==(102,76) else 'quarantined'
        w.writerow([*p,reason,ref.get(p,{}).get('upper',''),estimates.get(p,{}).get('upper_dB',''),m[p]['upper'],b[p]['upper']])
