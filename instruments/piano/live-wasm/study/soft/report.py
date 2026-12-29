"""Aggregate committed figures. The full score uses the same 255 observations as 1000."""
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
    ref={key(r):r for r in read('../decay/keys') if r['use']=='measured'}
    measured=read('all')
    cur={key(r):r for r in measured if (r['side']=='L')==(int(r['key'])<60)}
    assert len(measured)==528 and len(cur)==264 and len(ref)==255
    assert all(float(cur[k,38]['rms'])<float(cur[k,76]['rms'])<float(cur[k,115]['rms'])
               for k in range(21,109))
    cols='upper attack body late tail'.split()
    old={key(r):r for r in read('../decay/keys')}
    write('keys','key v use '+' '.join(m+'_'+c for m in ['recorded','1000','1100'] for c in cols),
          [[*k,old[k]['use'],*[old[k][m+'_'+c] for m in ['recorded','1000'] for c in cols],
            *[cur[k][c] for c in cols]] for k in sorted(cur)])
    summary=[]
    for l,h in [(21,108),(21,76),(77,108),(77,85),(86,94),(95,108)]:
        for v in [0,38,76,115]:
            ix=[p for p in ref if l<=p[0]<=h and v in (0,p[1])]
            for c in cols:
                old=[abs(float(ref[p]['1000_'+c])-float(ref[p]['recorded_'+c])) for p in ix]
                new=[abs(float(cur[p][c])-float(ref[p]['recorded_'+c])) for p in ix]
                assert all(map(isfinite,new))
                plus=sum(a>b for a,b in zip(old,new))
                minus=sum(a<b for a,b in zip(old,new))
                summary.append([l,h,v,len(ix),c,round(mean(old),4),round(mean(new),4),plus,minus,len(ix)-plus-minus])
                if h==76 and v==0:
                    drift=max(abs(float(cur[p][c])-float(ref[p]['1000_'+c])) for p in ix)
                    print('lower range max change',c,round(drift,4))
    write('summary','lo hi v n metric error1000 error1100 improved worse equal',summary)

def assess():
    rows={n:{key(r):r for r in read(n)} for n in ['ref','before','after','floor','duplex']}
    ref=rows['ref']
    assert len(ref)==95 and all(set(rows[n])==set(ref) for n in ['before','after','floor'])
    windows=[c for c in next(iter(ref.values())) if c.startswith('f')]
    def error(p,c,n):
        return abs(float(rows[n][p][c])-float(ref[p][c]))
    def above(p,c):
        value=rows['floor'][p][c]
        return value and float(value)>=10
    result=[]
    for label,low,high,vel,cols in [
        ('weak',77,108,38,windows),('late',77,108,38,windows[8:]),
        ('G6',91,91,38,windows),('G6_late',91,91,38,windows[8:]),
        ('Gsharp6',92,92,38,windows),('upper',77,108,0,['u20']),
        ('upper_late',77,108,0,['u200']),('third',77,90,0,['h20']),
        ('third_late',77,90,0,['h200']),('third_all',77,108,0,['h20'])]:
        for limit in ([0] if cols[0].startswith('h') else [0,10]):
            ix=[(p,c) for p in ref if low<=p[0]<=high and (not vel or p[1]==vel)
                for c in cols if not limit or above(p,c)]
            if not ix:continue
            old,new=([error(p,c,n) for p,c in ix] for n in ('before','after'))
            result.append([label,limit,len(ix),round(mean(old),4),round(mean(new),4),
                           sum(a>b for a,b in zip(old,new)),sum(a<b for a,b in zip(old,new))])
    write('metrics','set min_contrast_db n error1000 error1100 improved worse',result)
    fields=['u20','h20','f880','f2200']
    write('short','key v '+' '.join(c+'_off_minus_on' for c in fields),
          [[*p,*[round(float(row[c])-float(rows['after'][p][c]),4) for c in fields]]
           for p,row in rows['duplex'].items()])
    for f,size in [('loss',192),('color',144),('felt',72),('filter',72)]:
        data=read(f)
        assert len(data)==size
        for r in data:
            if float(r['a'])==float(r['b'])==1:
                assert all(r[c]==rows['before'][key(r)][c] for c in list(r)[5:]),(f,key(r))
def index():
    idx=[]
    for name,start,end in [('before',1001,1032),('loss',1033,1056),('color',1057,1080),('timing',1081,1090)]:
        count=Counter(int(r['id']) for r in read(name))
        assert sorted(count)==list(range(start,end+1))
        idx.extend([i,name+'.csv',i,count[i]] for i in sorted(count))
    for i,r in enumerate(read('clock')):
        assert r['exact1100']==r['exact1000']=='true'
        idx.append([1091+i,'clock.csv',r['rate'],1])
    for i,(name,size) in enumerate([('burst',2),('midi',1),('all',528),('room',4)]):
        assert len(read(name))==size
        idx.append([1097+i,name+'.csv','all',size])
    assert [r[0] for r in idx]==list(range(1001,1101))
    write('index','id table selector rows',idx)
if __name__=='__main__':
    compare()
    assess()
    index()
