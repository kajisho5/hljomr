"""Follow isolate.py in the same scratch copy. Do not patch a checkout."""
from pathlib import Path
import subprocess, sys, csv
import numpy as np
src = Path(sys.argv[1]).resolve()
out = Path(sys.argv[2]).resolve()
if (src.parent/'nocturne-response').exists() or any((d/'.git').exists() for d in [src,*src.parents]):
    raise ValueError('Expected temporary copy.')
file = src/'src/live.rs'
s = file.read_text(encoding='utf8')
assert 'pub debug_mask: u32,' in s and 'pub per_key:' not in s
s = s.replace('pub debug_mask: u32,', 'pub debug_mask: u32, pub per_key: [f32;88],')
s = s.replace('debug_mask: 0,', 'debug_mask: 0, per_key: [0.;88],')
a = 'if self.debug_mask & 4 != 0 && k.midi != 68'
s = s.replace(a, '''self.per_key[usize::from(k.midi - 21)] = direct;
                if self.debug_mask == u32::from(k.midi) << 12 {direct=0.;}
                '''+a)
file.write_text(s, encoding='utf8')
rust = Path(__file__).with_name('trace.rs').read_text(encoding='utf8')
rust = rust.replace('0..3600','0..115200').replace('i == 225','i == 7200').replace('i == 600','i == 19200')
rust = rust.replace('[[0.; 3]; 32]', '[[0.; 3]; 1]')
rust = rust.replace('for q in y {', '''if i>=7776 {
        if args[0] == 1024 {for v in p.per_key {o.write_all(&v.to_le_bytes()).unwrap();}}
        for q in y {''')
rust = rust.replace('for q in y {','for q in y {').rstrip()+'\n}'
(src/'examples/radiation4.rs').write_text(rust,encoding='utf8')
subprocess.run(['cargo',*sys.argv[3:],'build','--release','--features','live','--example','radiation4','--offline'],cwd=src,check=True)
exe = src/'target/release/examples'/('radiation4.exe' if sys.platform=='win32' else 'radiation4')
def run(m,c,h=1):
    x = subprocess.check_output([exe,str(m),str(c),str(h)])
    return np.frombuffer(x,dtype='<f4').reshape(-1,90 if m==1024 else 2).astype(float)

def db(x):
    return 10*np.log10(np.mean(x*x)+1e-30)

def win(x,t):
    i=round(t*48000)
    return x[i:i+5760]

def corr(x,y):
    return np.dot(x,y)/np.sqrt(np.dot(x,x)*np.dot(y,y)+1e-40)

dominant = set()
with (out/'bykey.csv').open('w',newline='') as f:
    w = csv.writer(f)
    w.writerow('cc64 t midi dir_dB corr68 cancel_dB H1_phase_deg H2_phase_deg H3_phase_deg'.split())
    for c in [88,127]:
        sig = run(1024,c)
        for t in [.032,.36,.56,.86,1.36,1.86]:
            keys = win(sig,t)[:,:88].T
            ref = keys[47]
            total = keys.sum(axis=0)
            score = []
            phases = np.exp(-2j*np.pi*415.3047*np.arange(1,4)[:,None]*np.arange(5760)/48000)*np.hanning(5760)
            z = phases@keys.T
            angle = np.angle(z*z[:,47:48].conjugate(),deg=True)
            for k,x in enumerate(keys):
                w.writerow([c,t,k+21,db(x),corr(x,ref),db(total)-db(total-x),*angle[:,k]])
                if k!=47: score.append((round(db(x)-db(ref),2),k+21,round(corr(x,ref),3)))
            if t==.56:
                print('depth',c,'dir vs ref and correlation',sorted(score,reverse=True)[:6],flush=True)
                dominant.add(max(score)[1])
with (out/'mute.csv').open('w',newline='') as f:
    w = csv.writer(f)
    w.writerow('held eliminated_key t delta_dB'.split())
    for h in [1,0]:
        signals = {k: [run(k<<12,c,h) for c in [88,127]] for k in [0,*sorted(dominant)]}
        for k, (a,b) in signals.items():
            for t in [.032,.36,.56,.86,1.36,1.86]:
                v = db(win(a,t))-db(win(b,t))
                if t==.56: print(h,k,v,flush=True)
                w.writerow([h,k,t,v])
