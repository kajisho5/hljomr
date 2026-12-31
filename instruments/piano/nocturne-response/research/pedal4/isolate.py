"""Offline ablation for 5014453. Requires numpy, Rust 1.85 or newer.
Usage: python isolate.py PATH_TO_FRESH_PHYSICS_COPY RESULTS [toolchain]
This edits the disposable copy. Never point it at the source checkout.
"""
from pathlib import Path
import subprocess
import sys
import csv
import numpy as np

src = Path(sys.argv[1]).resolve()
out = Path(sys.argv[2]).resolve()
out.mkdir(parents=True, exist_ok=True)
if (src.parent / 'nocturne-response').exists() or any((d/'.git').exists() for d in [src, *src.parents]):
    raise ValueError("Use a temporary copy outside the repository.")
file = src / 'src/live.rs'
s = file.read_text(encoding='utf8')
assert 'debug_mask' not in s
for a, b in [
    ('pub struct Live {', 'pub struct Live {\n    pub debug_mask: u32,'),
    ('Ok(Self {', 'Ok(Self {\n            debug_mask: 0,'),
    ('let free = full', 'let free = self.debug_mask == 0 && full'),
    ('let reaction = displacement - b.correction * xb;',
     '''let reaction = displacement - b.correction * xb;
        let reaction = if self.debug_mask & 1 != 0 && k.midi != 68 {0.} else {reaction};'''),
    ('b.previous = displacement;', 'b.previous = displacement;'),
    ('let xb = project(&b.projection, &panel) + ends[port];',
     '''let xb = project(&b.projection, &panel) + ends[port];
        let xb = if self.debug_mask & 2 != 0 && k.midi == 68 {0.} else {xb};'''),
    ('if f.0 != 0 {\n                    drive[', '''if self.debug_mask & 4 != 0 && k.midi != 68 {direct = 0.;}
        if self.debug_mask & 8 != 0 && k.midi == 68 {direct = 0.;}
        if f.0 != 0 {
                    drive['''),
    ('zones[usize::from(k.midi >= 49)] += bridge_sound;',
     'if self.debug_mask & 4 == 0 || k.midi == 68 {zones[usize::from(k.midi >= 49)] += bridge_sound;}'),
    ('y[2] += self.mechanical * m.sample();', 'if self.debug_mask & 16 == 0 {y[2] += self.mechanical * m.sample();}'),
    ('y[2] += mode.sample();', 'if self.debug_mask & 32 == 0 {y[2] += mode.sample();}'),
    ('y[2] += (0.128 * r.v * p.readout[j]) as f32;', 'if self.debug_mask & 64 == 0 {y[2] += (0.128 * r.v * p.readout[j]) as f32;}'),
    ('let port = usize::from(k.midi >= 77);', '''if self.debug_mask & 128 != 0 && k.midi != 68 {loss = b.speed_loss;}
                if self.debug_mask & 256 != 0 && k.midi == 68 {loss = b.speed_loss;}
                let port = usize::from(k.midi >= 77);'''),
    ('let mut loss = if k.held && k.env == 0.', '''if self.debug_mask & 512 != 0 && k.midi == 68 && k.held {k.env = 0.;}
                let mut loss = if k.held && k.env == 0.'''),
]:
    assert s.count(a) == 1, a
    s = s.replace(a,b)
file.write_text(s,encoding='utf8')
(src/'examples/trace.rs').write_bytes(Path(__file__).with_name('trace.rs').read_bytes())
subprocess.run(['cargo', *sys.argv[3:], 'build', '--release','--example','trace','--features','live','--offline'],cwd=src,check=True)
exe = src / 'target/release/examples' / ('trace.exe' if sys.platform=='win32' else 'trace')
def level(v):
    return 10*np.log10((v*v).mean()+1e-30)

def render(m,c,h):
    raw = subprocess.check_output([exe,str(m),str(c),str(h)])
    return np.frombuffer(raw,dtype='<f4').reshape(-1,2)[7776:].astype(float)

with (out/'isolate.csv').open('w',newline='') as f:
    w = csv.writer(f)
    w.writerow('mask held t cc88_dBFS cc127_dBFS delta difference_dBFS'.split())
    for h in (1,0):
        for m in [0,1024,4,1,2,16,32,64,128,256,512,8,7]:
            x, y = [render(m,c,h) for c in [88,127]]
            for t in [.032,.36,.56,.86,1.36,1.86]:
                i=round(t*48000)
                a,b=x[i:i+5760],y[i:i+5760]
                w.writerow([m,h,t,level(a),level(b),level(a)-level(b),level(a-b)])
                if t==.56: print(h,m,*[round(v,3) for v in (level(a),level(b),level(a)-level(b))], flush=True)
            f.flush()
