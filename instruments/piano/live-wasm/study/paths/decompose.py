"""EXP802–889. No microphone transfer assumption. Use three-channel vector energy."""
import csv,sys
from pathlib import Path
import numpy as np

root=Path(__file__).resolve().parent
sys.path.insert(0,str(root.parent/'reduction'))
from infer import reliable
from measure import start_index

edges=[21,35,45,60,77,86,95,109]
group=lambda k: int(np.searchsorted(edges,k,side='right')-1)
names='strings cabinet rim coupled mechanical projection wound plate case filter chassis'.split()
windows=[(0,20),(20,180),(200,360),(440,600),(880,1040)]
times='attack body late tail'.split()

def inspect(x,k):
    total=x.sum(1)
    pos=start_index(total.sum(1).astype(float),48000,440*2**((k-69)/12))
    assert pos+49920<=len(x)
    for i,(lo,hi) in enumerate(windows):
        a=x[pos+48*lo:pos+48*hi].transpose(0,2,1).reshape(-1,11).astype(float)
        g=a.T@a
        norm=np.sqrt(g.diagonal())
        corr=g/np.maximum(np.outer(norm,norm),1e-28)
        np.fill_diagonal(corr,0)
        e=g.sum()
        assert e>0
        def change(scale):
            return 10*np.log10(np.maximum(1e-24,1+(scale**2*g.diagonal()-2*scale*g.sum(1))/e))
        yield np.stack([20*np.log10(np.maximum(1e-12,norm/np.sqrt(e))), change(1.), change(.5)]),corr

def run(folder):
    raw=np.empty((264,5,3,11))
    cor=np.empty((264,5,11,11))
    keys=[]
    for v in [115,76,38]:
        data=np.memmap(folder/f'p{v}',mode='r',dtype='<f4',shape=(88,57600,11,3))
        for k,x in enumerate(data,21):
            for w,(s,c) in enumerate(inspect(x,k)):
                raw[len(keys),w]=s
                cor[len(keys),w]=c
            keys.append((k,v))
    assert np.isfinite(raw).all() and np.isfinite(cor).all()
    with (root/'paths.csv').open('w') as f:
        writer=csv.writer(f,lineterminator='\n')
        writer.writerow('id lo hi path start end n level_db mute_delta_db half_delta_db partner signed_corr'.split())
        for j,(lo,hi) in enumerate(zip(edges,edges[1:])):
            ix=[i for i,(k,v) in enumerate(keys) if lo<=k<hi]
            for h,name in enumerate(names):
                for w,t in enumerate(windows):
                    r=cor[ix,w,h].mean(0)
                    o=np.argmax(abs(r))
                    writer.writerow([802+11*j+h,lo,hi-1,name,*t,len(ix),
                        *np.round(np.median(raw[ix,w,:,h],axis=0),5),names[o] if r[o] else '-',round(r[o],5)])
    # Exact attenuation of one additive contribution with all others frozen.
    # Delta of relative energy across windows (dry, not a microphone prediction).
    with (root/'sensitivity.csv').open('w') as f:
        writer=csv.writer(f,lineterminator='\n')
        writer.writerow(['id','path','key','v',*times])
        for h,name in enumerate(names):
            for i,(k,v) in enumerate(keys):
                y=raw[i,:,2,h]
                writer.writerow([879+h,name,k,v,*np.round(y[[0,2,3,4]]-y[1],5)])
    np.savez(folder/'analysis.npz',raw=raw,cor=cor,keys=keys)
if __name__=='__main__':
    run(Path(sys.argv[1]))
