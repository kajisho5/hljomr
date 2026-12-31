"""EXP-PNO-1800. Is the moving launch origin audible? Offline only.
Prediction: unchanged cold first note, larger changes on held-pedal
restrikes, smooth response to timing. Reject if new accents or instability.
Run with Python, NumPy and Cargo. Supply a new directory as argv[1].
"""
from pathlib import Path
import csv, shutil, subprocess, sys
import numpy as np
p=Path(__file__).resolve().parents[3]
d=Path(sys.argv[1]).resolve()
d.mkdir(parents=True)
lab=d/'physics'
shutil.copytree(p/'physics',lab,ignore=shutil.ignore_patterns('target','.git'))
src=lab/'src/live.rs'
s=src.read_text()
s=s.replace('    track_work: bool,','    track_work: bool,\n    origin: f64,')
s=s.replace('    history: u8,','    history: u8,\n    pub origin: f64,').replace('            history: 0,','            history: 0,\n            origin: 0.,')
s=s.replace('b.track_work =','b.origin = self.origin;\n            b.track_work =')
if '--launch' in sys.argv:
 # Separate the work-based felt memory from legacy pre-launch velocity feedback.
 s=s.replace('self.history = mask & 15;', 'self.history = mask & 31;')
 s=s.replace('self.history & 1 == 0 && f.on(100)', '(self.history & 1 == 0) != (self.history & 16 != 0) && f.on(100)')
src.write_text(s)
for src in (src,lab/'src/live/treble.rs'):
 s=src.read_text()
 a=s.index('k.pos = weight *')
 b=s.index(';',a)
 x=s[a:b].split('=',1)[1].split('- (s.hit')[0].strip()
 src.write_text(s[:a]+f'''let x = {x};
            let gap = (s.hit * 0.001).min(0.00035);
            // Modulate distance along the actual approach; avoid initial penetration.
            k.pos = x - gap - (self.origin*x).clamp(-0.8*gap,0.8*gap)'''+s[b:])
a=(p/'nocturne-response/research/pedal4/brake.rs').read_text().replace('p.string_response(true);','p.history_response(std::env::args().nth(1).unwrap().parse().unwrap());').replace('p.debug_mask','p.origin').replace('p.origin = std::env::args().nth(1)','p.origin = std::env::args().nth(2)')
(lab/'examples/gap5.rs').write_text(a)
subprocess.run(['cargo','build','--release','--features','live','--locked','--offline','--example','gap5'],cwd=lab,check=True)
events=[]
for j,(k,h,ped) in enumerate([(68,.25,0),(68,.251,127),(68,.25,127),(68,.25,88),(57,.18,0),(60,.33,64),(68,.33,115),(71,.15,0)]):
 t=4*j
 events.append((t,176,64,ped))
 for i in range(9):
  v=76 if j<5 else [115,38,38,38,76,115,38,38,38][i]
  events.extend([(t+.15+i*h,144,k,v),(t+.27+i*h,128,k,64)])
 events.append((t+3.22,176,64,0))
z='\n'.join(' '.join(map(str,[round(t*48000),*e])) for t,*e in events)+'\n1536576 0 0 0\n'
def db(v):return float(10*np.log10(np.mean(v*v,dtype=float)+1.e-30))
def corr(x,y):return float(np.vdot(x,y)/(np.linalg.norm(x)*np.linalg.norm(y)))
def run(test):
 m,o=test
 raw=subprocess.check_output([lab/'target/release/examples'/('gap5.exe' if sys.platform=='win32' else 'gap5'),str(m),str(o)],input=z.encode())
 x=np.frombuffer(raw,dtype='<f4').reshape(-1,2)[576:]
 assert np.isfinite(x).all() and abs(x).max()<.95
 np.save(d/f'{m}_{o}.npy',x)
 rows=[]
 for i,(t,s,k,v) in enumerate(e for e in events if e[1]==144):
  j=round(t*48000);y=x[j:j+4800]
  if i%9==0:first=y
  r=baseline[j:j+4800] if baseline is not None else y
  rows.append([m,o,1+i//9,1+i%9,t,k,v,db(y),float(abs(y).max()),corr(y,first),corr(y,r),db(y-r)-db(r),db(y)-db(r)])
 return rows
baseline=None
rows=run((15,0))
baseline=np.load(d/'15_0.npy')
for m,o in ([(31,0),(14,0),(30,0)] if '--launch' in sys.argv else [(15,1),(15,.5),(14,0),(13,0),(11,0),(7,0),(0,0),(1,0),(2,0),(4,0),(8,0)]):
 rows+=run((m,o))
 print(m,o,flush=True)
with (d/'Gap.csv').open('w',newline='') as f:
 wr=csv.writer(f)
 wr.writerow('mask origin group strike time key velocity db peak corr_first corr_live diff_signal_db change_db'.split())
 wr.writerows(rows)
