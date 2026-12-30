"""After geometry.py. Offline perturbation, supply a local MIDI file."""
import csv,sys,subprocess,mido,numpy as np
from pathlib import Path
src,out,mid = (Path(n).resolve() for n in sys.argv[1:4])
if (src.parent/'nocturne-response').exists() or any((d/'.git').exists() for d in [src,*src.parents]):
    raise ValueError('Use a fresh scratch copy.')
file=src/'src/live.rs'
s=file.read_text(encoding='utf8')
a='let mut loss = (50. * k.env * k.env) as f32'
assert s.count(a)==1 and 'pub per_key:' in s
s=s.replace(a,'''let alpha = match self.debug_mask {
        2048 => 0.16, 4096 => 0.32, 8192 => 0.32 * (1. - k.env), _ => 0.,
    };
    let strength = 1. - alpha * (1. - ease((f64::from(k.midi) - 45.) / 22.));
    let mut loss = (strength * 50. * k.env * k.env) as f32''')
file.write_text(s,encoding='utf8')
(src/'examples/brake4.rs').write_bytes(Path(__file__).with_name('brake.rs').read_bytes())
subprocess.run(['cargo',*sys.argv[4:],'build','--release','--features','live','--example','brake4','--offline'],cwd=src,check=True)
exe = src/'target/release/examples'/('brake4.exe' if sys.platform=='win32' else 'brake4')
t=0.
lines=[]
for e in mido.MidiFile(mid):
    t+=e.time
    if t>19.29: break
    if e.type in ['note_on','note_off','control_change']:
        lines.append('%d %d %d %d'%(round(t*48000),*e.bytes()))
lines.append('%d 0 0 0'%round(19.29*48000))
with (out/'brake.csv').open('w',newline='') as f:
    w=csv.writer(f)
    w.writerow('mask time dBFS'.split())
    for m in [0,2048,4096,8192]:
        r=subprocess.check_output([exe,str(m)],input=('\n'.join(lines)+'\n').encode())
        y=np.frombuffer(r,dtype='<f4').reshape(-1,2)[576:].astype(float)
        assert np.isfinite(y).all()
        for t in np.arange(0,19.24,.04):
            a=y[round(t*48000):round((t+.04)*48000)]
            level=10*np.log10(np.mean(a*a)+1e-30)
            if round(t,2) in [18.8,19.2]: print(m,round(t,2),level,flush=True)
            w.writerow([m,round(t,2),level])
        f.flush()
