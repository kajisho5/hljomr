"""Aggregate committed figures. The full score uses the same 255 observations as 900."""
import csv
from pathlib import Path
from statistics import mean
from math import isfinite
from collections import Counter

root=Path(__file__).resolve().parent

def read(name):
    with (root/(name+'.csv')).open() as f:
        return list(csv.DictReader(f))

def write(name,header,rows):
    with (root/(name+'.csv')).open('w') as f:
        out=csv.writer(f,lineterminator='\n')
        out.writerow(header.split())
        out.writerows(rows)

def key(r):
    return int(r['key']),int(r['v'])

def compare():
    ref={key(r):r for r in read('../paths/keys') if r['use']=='measured'}
    measured=read('all')
    cur={key(r):r for r in measured if (r['side']=='L')==(int(r['key'])<60)}
    assert len(measured)==528 and len(cur)==264 and len(ref)==255
    assert all(float(cur[k,38]['rms'])<float(cur[k,76]['rms'])<float(cur[k,115]['rms'])
               for k in range(21,109))
    cols='upper attack body late tail'.split()
    old={key(r):r for r in read('../paths/keys')}
    write('keys','key v use '+' '.join(m+'_'+c for m in ['recorded','900','1000'] for c in cols),
          [[*k,old[k]['use'],*[old[k][m+'_'+c] for m in ['recorded','900'] for c in cols],
            *[cur[k][c] for c in cols]] for k in sorted(cur)])
    summary=[]
    for l,h in [(21,108),(21,76),(77,108),(77,85),(86,94),(95,108)]:
        for v in [0,38,76,115]:
            ix=[p for p in ref if l<=p[0]<=h and v in (0,p[1])]
            for c in cols:
                old=[abs(float(ref[p]['900_'+c])-float(ref[p]['recorded_'+c])) for p in ix]
                new=[abs(float(cur[p][c])-float(ref[p]['recorded_'+c])) for p in ix]
                assert all(map(isfinite,new))
                plus=sum(a>b for a,b in zip(old,new))
                minus=sum(a<b for a,b in zip(old,new))
                summary.append([l,h,v,len(ix),c,round(mean(old),4),round(mean(new),4),plus,minus,len(ix)-plus-minus])
                if h==76 and v==0:
                    drift=max(abs(float(cur[p][c])-float(ref[p]['900_'+c])) for p in ix)
                    print('lower range max change',c,round(drift,4))
    write('summary','lo hi v n metric error900 error1000 improved worse equal',summary)
    times=['f200','f440','f880']
    def vals(t):
        return [[r[c] for c in times] for r in t]
    focus=[]
    base={key(r):r for r in read('../paths/tone900')}
    src={key(r):r for r in read('../paths/toneref')}
    for k in range(90,94):
        for v in [38,76,115]:
            p=k,v
            a=ref[p]
            focus.append([973+len(focus),k,v,a['recorded_upper'],a['900_upper'],cur[p]['upper'],
                          *sum(vals([src[p],base[p],cur[p]]),[])])
    write('focus','id key v upper_ref upper900 upper1000 '+
          ' '.join(t+'_'+m for m in ['ref','900','1000'] for t in times),focus)
    scores=[]
    for file in ['trial','long']:
        rows=read(file)
        assert len(rows)==600
        for i in range(907,913):
            group=[r for r in rows if int(r['id'])==i]
            def envelope(name):
                return [float(r['fundamental_db']) for r in group if r['source']==name and r['release_ms']!='400']
            a=envelope('ref')
            for m in ['900','1000']:
                b=envelope(m)
                c=[float(r['fundamental_db']) for r in group if r['source']==m and r['release_ms']=='400']
                assert len(a)==len(b)==len(c)==20
                error=[abs(x-y) for x,y in zip(a,b)]
                scores.append([file,i,m,*key(group[0]),round(mean(error[1:]),4),round(mean(error[9:]),4),
                               a[8],b[8],round(max(abs(x-y) for x,y in zip(b,c)),4)])
    write('envelope','take id model key v error_19 error_after_1s ref880 model880 release_delta_max',scores)
    for m in ['900','1000']:
        for col in [5,6]:
            print(m,col,mean(row[col] for row in scores if row[0]=='long' and row[2]==m))

def index():
    found={}
    def put(i,name,n):
        assert n>0 and i not in found
        found[i]=[i,name+'.csv',n]
    for file in ['long','grid','gain','focus','timing']:
        for i,n in Counter(int(r['id']) for r in read(file)).items():
            assert n==dict(long=100,grid=8,gain=16,focus=1,timing=2)[file]
            put(i,file,n)
    for i,r in enumerate(read('clock'),985):
        assert r['exact1000']==r['exact900']=='true'
        put(i,'clock',1)
    for i,f in enumerate(['burst','midi','all','room'],997):
        put(i,f,len(read(f)))
    assert sorted(found)==list(range(907,1001))
    write('index','id table rows',[found[i] for i in sorted(found)])

if __name__=='__main__':
    compare()
    index()
