"""One row per strike. All audio inputs stay outside the repository."""
from pathlib import Path
import sys
import csv
import hashlib
import subprocess
import numpy as np
from scipy.signal import butter,sosfilt

root=Path(__file__).resolve().parent
sys.path.insert(0,str(root.parent/'radiation'))
from spectra import LAYERS,NAMES,db,spectrum,start_index

notes=[(k,v) for v in (115,76,38) for k in range(21,109)]
cols='upper attack body late tail'.split()
def inspect(x,r,k):
    f=440*2**((k-69)/12)
    pos=start_index(x,r,f)
    if pos+round(1.04*r)>len(x):
        return None
    a=spectrum(x,r,pos)
    p,q,w=[round(f*t) for t in (1.5,4.5,7.5)]
    l,h=int(f-max(.03*f,10)),int(f+max(.06*f,10))
    def norm(y):
        return np.linalg.norm(y)+1e-15
    ref=norm(a[l:h])
    upper=db(norm(a[int(1.5*f):20000])/ref)
    if k<45:
        upper=db(norm(a[q:20000])/norm(a[p:q]))
    def rms(t,u):
        y=x[pos+round(t*r):pos+round(u*r)]
        return norm(y)/np.sqrt(len(y))
    energy=rms(.02,.18)
    times=[db(rms(t,u)/energy) for t,u in [(0,.02),(.2,.36),(.44,.60),(.88,1.04)]]
    result=list(np.round([upper,*times,db(energy),db(norm(a[p:q])/ref),db(norm(a[q:w])/ref),
        db(norm(a[w:20000])/ref) if w<20000 else 0.,pos*1000/r,l+a[l:h].argmax()],3))
    if w>=20000: result[8]=''
    if q>=20000: result[7]=''
    return result

def run(kind,path):
    writer=csv.writer(sys.stdout,lineterminator='\n')
    writer.writerow(['key','v','side','status',*cols,'rms','p2_4','p5_7','p8plus','start','peak_hz'])
    seen={}
    if kind!='ref':
        n={'mic':2,'sum':3}[kind]
        allx=np.memmap(path,dtype='<f4',mode='r',shape=(264,57600,n))
    for i,(k,v) in enumerate(notes):
        status='ok'
        if kind=='ref':
            src=path/f'Piano.{LAYERS[v]}.{NAMES[k%12]}{k//12-1}.aiff'
            if not src.exists():
                writer.writerow([k,v,'-','missing',*['']*11])
                continue
            b=subprocess.check_output(['ffmpeg','-v','error','-threads','1','-i',src,'-t','7','-ac','2','-ar','44100','-f','f32le','-'])
            finger=hashlib.sha256(b).digest()
            if finger in seen: status='duplicate-'+seen[finger]
            seen[finger]=f'{k}-{v}'
            x=np.frombuffer(b,'<f4').reshape(-1,2)
            rate=44100
        else:
            x=allx[i]
            rate=48000
            if n==3:x=x.sum(-1,keepdims=True)
        assert np.isfinite(x).all() and np.any(x)
        for side,y in enumerate(x.T):
            row=inspect(y.astype(float),rate,k)
            writer.writerow([k,v,'LR'[side] if x.shape[1]==2 else 'S',status if row else 'short',*(row or ['']*11)])
if __name__=='__main__':run(sys.argv[1],Path(sys.argv[2]))
