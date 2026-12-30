"""Follow radiation.py, using the scratch copy it instrumented."""
from pathlib import Path
import subprocess, sys, csv
import numpy as np
src = Path(sys.argv[1]).resolve()
out = Path(sys.argv[2]).resolve()
if (src.parent/'nocturne-response').exists() or any((d/'.git').exists() for d in [src,*src.parents]):
    raise ValueError("Run only outside a checkout.")
file = src / 'examples/radiation4.rs'
s = file.read_text(encoding='utf8')
assert 'p.per_key' in s and '0..115200' in s
s = s.replace('0..115200','0..55200').replace('on(68,','on(args[3] as u8,')
(src/'examples/geometry4.rs').write_text(s,encoding='utf8')
subprocess.run(['cargo',*sys.argv[3:],'build','--release','--features','live','--example','geometry4','--offline'],cwd=src,check=True)
exe = src/'target/release/examples'/('geometry4.exe' if sys.platform=='win32' else 'geometry4')
def run(k,c):
    x = subprocess.check_output([exe,'1024',str(c),'1',str(k)])
    return np.frombuffer(x,dtype='<f4').reshape(-1,90)[:,:88].T.astype(float)
def db(x):
    return 10*np.log10(np.mean(x*x)+1e-30)
def readout(z,d,x):
    if not d: return z.sum(axis=0)
    r = np.hypot(np.linspace(-.68,.68,88)-x,d)
    delay = (r-r.min())*48000/343
    base = np.arange(5760)
    target = base[None,:]+240-delay[:,None]
    k = np.arange(88)[:,None]
    i = target.astype(int)
    f = target-i
    return (((1-f)*z[k,i] + f*z[k,np.minimum(i+1,z.shape[1]-1)])*d/r[:,None]).sum(axis=0)
def sample(y,d,width):
    if not d: return np.stack([readout(y[:,240:],0,0)]*2)
    return np.stack([readout(y,d,x) for x in [-width/2,width/2]])
with (out/'geometry.csv').open('w',newline='') as f:
    w=csv.writer(f)
    w.writerow('key time range_m width_m delta_dB delta_mono_dB corr127 mono_penalty127_dB'.split())
    for k in [68,55,57,60,65,67,69,70,71,72,73]:
        pair=[run(k,c) for c in (88,127)]
        for t in [.032,.36,.56,.86]:
            i = round(48000*t)
            for d,width in [(0,0),(.8,.18),(.8,.7),(.4,.7),(1.5,.18)]:
                a,b = [sample(x[:,i-240:i+5760],d,width) for x in pair]
                am,bm = a.mean(axis=0),b.mean(axis=0)
                w.writerow([k,t,d,width,db(a)-db(b),db(am)-db(bm),np.corrcoef(b)[0,1],db(bm)-db(b)])
                if k==68 and t==.56: print(k,d,width,db(a)-db(b),db(am)-db(bm),flush=True)
        f.flush()
