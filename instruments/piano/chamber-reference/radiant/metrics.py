"""Binaural short-time levels. Partial bands centred on theoretical harmonics.
Neither estimates of isolated wire amplitude nor instantaneous phase."""
from pathlib import Path
import numpy as np
import sys,csv
sr=48000
def db(x):return 10*np.log10(np.maximum(x,1e-28))
def read(p):
    y=np.fromfile(p,'<f4').astype(float)
    return np.tile(y[:,None],(1,2)) if p.suffix=='.point' else y.reshape(-1,2)
def features(x,key,seq):
    def cut(a,b):return x[round(sr*(.15+a)):round(sr*(.15+b))]
    def rms(a,b):return db(np.mean(cut(a,b)**2))
    def band(a,b):
        y=cut(a,b)
        p=np.sum(abs(np.fft.rfft(y*np.hanning(len(y))[:,None],axis=0))**2,axis=1)
        f=np.fft.rfftfreq(len(y),1/sr)
        return db(p[f>2500].sum()/p.sum())
    ref=rms(.04,.1)
    r=dict(rms=ref,edge=rms(0,.01)-ref,hf=band(.02,.10),hf2=band(.2,.45),
            lr=np.corrcoef(x.T)[0,1],mono=db(np.mean(x.mean(1)**2)/np.mean(x*x)))
    if seq in ('Tap','Repeat','Touch'):
        step=.33 if seq=='Touch' else .251
        notes=[cut(t,t+.10) for t in np.arange(9)*step]
        power=db(np.mean(np.array(notes)**2,axis=(1,2)))
        r['range']=np.ptp(power)
        r['similarity']=np.median([np.corrcoef(a.flatten(),b.flatten())[0,1] for a,b in zip(notes,notes[1:])])
        r.update({f'strike{i+1}':v-power[0] for i,v in enumerate(power)})
        return r
    f=440*2**((key-69)/12)
    t=np.arange(5,245)*.02
    n=4800
    idx=np.rint((t+.15)*sr).astype(int)[:,None]+np.arange(-n//2,n//2)
    win=np.hanning(n)
    hz=f*np.arange(1,7)
    # Integrate local power in +/-25 Hz by multiple demodulators.
    spec=np.abs(np.fft.rfft(x[idx]*win[None,:,None],axis=1))**2
    bins=np.fft.rfftfreq(n,1/sr)
    p=db(np.array([spec[:,abs(bins-b)<25].sum((1,2)) for b in hz]).T)
    for j in range(6):
        for u in (0.1,1.,3.,4.6):
            i=round(u*50)-5
            r[f'H{j+1}_{u}']=p[i,j]-(p[0,j] if i else p[0,0])
    h2=p[:,1]-p[0,1]
    r['dip']=h2[(t>=.6)&(t<=1.5)].min()
    r['rebound']=h2[(t>1.5)&(t<3.2)].max()-r['dip']
    r['tail']=rms(4.5,5)-ref
    return r
def measure(root,key,seq,paths):
    rows={}
    for f in paths:
        rows[f.stem+('P' if f.suffix=='.point' else '')]=features(read(f),key,seq)
    ref=next(iter(rows.values()))
    for row in rows.values():
        for t in ['1.0','3.0','0.1']:
            ks=[f'H{i}_{t}' for i in (range(2,7) if t=='0.1' else range(1,5))]
            if ks[0] in row:row['err'+t]=np.median([abs(row[k]-ref[k]) for k in ks])
    with (root/f'{key}-{seq}.csv').open('w',newline='') as out:
        cw=csv.writer(out)
        cw.writerow(['model',*ref])
        for name,row in rows.items():cw.writerow([name,*row.values()])
    cols=('range similarity '+' '.join('strike'+str(i) for i in range(2,10)) if 'range' in ref else 'edge hf hf2 lr mono dip rebound tail err1.0 err3.0 err0.1 H2_0.1 H3_0.1 H4_0.1 H1_1.0 H2_1.0 H1_3.0 H2_3.0').split()
    print('name',*cols)
    for name,row in rows.items():print(name.replace('-48000-160-near',''),*[round(row[k],2) for k in cols])
if __name__=='__main__':
    measure(Path(sys.argv[1]),int(sys.argv[2]),sys.argv[3],list(map(Path,sys.argv[4:])))
