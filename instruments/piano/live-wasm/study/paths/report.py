"""Summarize the same 255 isolated strikes for all comparisons."""
from decompose import root, reliable, np, csv, edges, times
from collections import defaultdict

def read(path):
    with path.open() as f:
        return list(csv.DictReader(f))

def mic(path,primary):
    return {(int(r['key']),int(r['v'])):r for r in read(path)
        if r['side']==('L' if (int(r['key'])<60)==primary else 'R')}

def tones(path):
    return {(int(r['key']),int(r['v'])):r for r in read(path)}

def score(ref,model,keys,cols):
    d=np.array([[float(model[p][c])-float(ref[p][c]) for c in cols] for p in keys])
    assert np.isfinite(d).all()
    return list(np.round(abs(d).mean(0),4))

def report():
    red=root.parent/'reduction'
    valid=set(reliable())
    cols=['upper',*times]
    ranges=[(21,108),*((l,h-1) for l,h in zip(edges,edges[1:]))]
    versions={'801':red/'mic801.csv','trial':root/'trial.csv','900':root/'mic900.csv'}
    with (root/'scores.csv').open('w') as f,(root/'keys.csv').open('w') as g:
        out=csv.writer(f,lineterminator='\n')
        out.writerow(['id','model','side','lo','hi','velocity','n',*cols])
        keys=csv.writer(g,lineterminator='\n')
        keys.writerow(['key','v','use',*[s+'_'+t for s in ['recorded','801','900'] for t in cols]])
        for primary in [True,False]:
            ref=mic(red/'ref.csv',primary)
            models={n:mic(p,primary) for n,p in versions.items()}
            for name,m in models.items():
                assert len(m)==264
                if primary:
                    assert all(float(m[k,38]['rms']) < float(m[k,76]['rms']) < float(m[k,115]['rms']) for k in range(21,109))
                for i,(l,h) in enumerate(ranges):
                    for v in [0,38,76,115]:
                        ix=sorted(p for p in valid if l<=p[0]<=h and v in (0,p[1]))
                        out.writerow([889+i if i else 'all',name,'primary' if primary else 'other',l,h,v,len(ix),*score(ref,m,ix,cols)])
            if primary:
                for p in sorted(m):
                    keys.writerow([*p,'measured' if p in valid else 'excluded',
                                    *([ref[p][c] for c in cols] if p in valid else ['']*5),
                                    *[models[n][p][c] for n in ['801','900'] for c in cols]])
    with (root/'partials.csv').open('w') as f:
        out=csv.writer(f,lineterminator='\n')
        ref=tones(root/'toneref.csv')
        out.writerow('model lo hi v n f200 f440 f880'.split())
        for name in ['801','900']:
            m=tones(root/f'tone{name}.csv')
            for l,h in [(77,108),*ranges[-3:]]:
                for v in [0,38,76,115]:
                    ix=sorted(p for p in ref if l<=p[0]<=h and v in (0,p[1]))
                    out.writerow([name,l,h,v,len(ix),*score(ref,m,ix,['f200','f440','f880'])])
    index=defaultdict(list)
    for file in ['paths','sensitivity','scores']:
        for r in read(root/(file+'.csv')):
            if r['id']=='all': continue
            index[int(r['id'])].append((file,r.get('path',r.get('lo',''))))
    for i,f in enumerate(['clock','performance','burst','room'],897):
        tests=read(root/(f+'.csv'))
        assert len(tests)==[6,25,2,2][i-897], f
        index[i]=[(f,'')]*len(tests)
    assert sorted(index)==list(range(802,901)) and all(index.values())
    with (root/'index.csv').open('w') as f:
        out=csv.writer(f,lineterminator='\n')
        out.writerow('id table path_or_low_key rows'.split())
        for i,x in sorted(index.items()):
            out.writerow([i,x[0][0]+'.csv',x[0][1],len(x)])
if __name__=='__main__':
    report()
