"""Observe the exact midpoint plate dynamics at two receivers in a half space."""
from pathlib import Path
import numpy as np
from scipy import sparse, signal
import subprocess,sys,functools

def surface(tab,sr,grid=160,pose='near'):
    w,h=tab[0,:2]
    P,Q=grid,round(grid*h/w)
    x,y=(np.arange(P)+.5)/P,(np.arange(Q)+.5)/Q
    X,Y=np.meshgrid(x*w,y*h,indexing='ij')
    a,b=tab[:,2:4].astype(int).T
    sx=np.sin(np.pi*np.outer(np.arange(a.max()+1),x))
    sy=np.sin(np.pi*np.outer(np.arange(b.max()+1),y))
    maps=[]
    for side in [-1,1]:
        mx,my,mz=(w*.50+side*.092,-.24,.59) if pose=='player' else ((w*.47+side*.135,.44,.82) if pose=='loft' else ((w*.58+side*.205,.095,.71) if pose=='front' else (w*.52+side*.175,.29,.52)))
        if pose in ('hall','open'):
            mx,my,mz=w*.545+side*.238,.375+side*.092,.63
        r=np.sqrt((X-mx)**2+(Y-my)**2+mz**2).ravel()
        t=sr*r/343.
        it=t.astype(int)
        amp=1.20/(2*np.pi)*w*h/(P*Q)/r
        rows=np.r_[it,it+1]
        cols=np.tile(np.arange(len(t)),2)
        if pose=='hall':
            rt=np.sqrt((X-mx)**2+(Y-my)**2+(1.37+mz)**2).ravel()
            # Negative reflected pressure from underside, image approximation.
            t=np.r_[t,sr*rt/343.]
            amp=np.r_[amp,-.61*amp*r/rt]
            it=t.astype(int)
            rows=np.r_[it,it+1]
            cols=np.tile(cols,2)
        maps.append(sparse.csr_matrix((np.r_[amp*(1-(t-it)),amp*(t-it)],(rows,cols))))
    # Signed area weights include time of flight and cancellation.
    for start in range(0,len(a),48):
        s=slice(start,start+48)
        shapes=(sx[a[s],:,None]*sy[b[s],None,:]).reshape(-1,P*Q)
        yield start,[mat@shapes.T for mat in maps]

def transfer(tab,sr,grid,pose):
    # q/F=(1+z^-1)/[2m/h²(1-z^-1)² + k/2(1+z^-1)² + R(1-z^-2)]
    # Pressure from the second time difference of the actual displacement.
    size=int(sr*1.65)
    ir=np.zeros((2,4,size))
    for start,weights in surface(tab,sr,grid,pose):
        for idx in range(weights[0].shape[1]):
            f,m,sig,*g=tab[start+idx,4:]
            w=2*np.pi*f
            a=0.5*m*(w/np.tan(w/(2*sr)))**2
            b=0.5*m*w*w
            c=2*m*sig*sr
            den=[a+b+c,2*(b-a),a+b-c]
            for ch,W in enumerate(weights):
                x=np.zeros(size)
                x[:len(W)]=W[:,idx]
                q=signal.lfilter([1,1],den,x)
                acc=np.diff(q,n=2,prepend=[0.,0.])*sr**2
                for dest,factor in zip(ir[ch],g):
                    dest+=factor*acc
    return ir

@functools.lru_cache(maxsize=3)
def kernel(data,sr,grid,pose):
    import io
    return transfer(np.loadtxt(io.BytesIO(data)),sr,grid,pose)

def render(root,key,seq,case,sr=48000,grid=160,pose='near',name='run'):
    stem=root/name
    exe=root/('radiant.exe' if sys.platform=='win32' else 'radiant')
    subprocess.run([exe,stem,str(sr),str(key),str(seq),case],check=True)
    z=np.fromfile(str(stem)+'.bin','<f4').reshape(-1,5).astype(float)
    ir=kernel(Path(str(stem)+'.plate').read_bytes(),sr,grid,pose)
    y=np.array([sum(signal.oaconvolve(u,h)[:len(u)] for u,h in zip(z[:,[0,1,2,4]].T,H)) for H in ir]).T
    x=np.diff(z[:,3],prepend=0)*sr
    out=signal.resample_poly(np.column_stack((y,x)),1,sr//48000,axis=0)
    assert np.isfinite(out).all()
    return out

if __name__=='__main__':
    import argparse
    p=argparse.ArgumentParser()
    p.add_argument("root",type=Path)
    p.add_argument("key",type=int)
    p.add_argument("seq")
    p.add_argument("case",nargs='+')
    p.add_argument("--rate",type=int,default=48000)
    p.add_argument("--grid",type=int,default=160)
    p.add_argument("--pose",default="near",choices=["near","player","front","loft","open","hall"])
    p.add_argument("--id",default="run")
    args=p.parse_args()
    for case in args.case:
        y=render(args.root,args.key,args.seq,case,args.rate,args.grid,args.pose,args.id)
        name=f'{case}-{args.key}-{args.seq}-{args.rate}-{args.grid}-{args.pose}'
        root=args.root
        y[:,:2].astype('<f4').tofile(root/(name+'.f32'))
        y[:,2].astype('<f4').tofile(root/(name+'.point'))
        audit=(root/(args.id+'.audit')).read_bytes()
        (root/(name+'.txt')).write_bytes(audit)
        print(name, np.max(abs(y),axis=0),audit.splitlines()[-1],flush=True)
