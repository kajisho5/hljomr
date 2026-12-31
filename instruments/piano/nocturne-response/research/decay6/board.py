"""EXP-PNO-1810. Isolate the ten feed-forward body modes. No preset changes."""
from pathlib import Path
import shutil,subprocess,sys,csv
import numpy as np
p=Path(__file__).resolve().parents[3]
d=Path(sys.argv[1]).resolve()
d.mkdir(parents=True)
lab=d/'physics'
shutil.copytree(p/'physics',lab,ignore=shutil.ignore_patterns('target','.git'))
f=lab/'src/live.rs'
s=f.read_text().replace('    history: u8,','    history: u8,\n    pub no_case: bool,').replace('            history: 0,','            history: 0,\n            no_case: false,')
assert s.count('mode.v += 0.0155 * gain * load;')==1
f.write_text(s.replace('mode.v += 0.0155 * gain * load;', 'if !self.no_case {mode.v += 0.0155 * gain * load;}'))
a=(p/'nocturne-response/research/pedal4/brake.rs').read_text().replace('p.string_response(true);','p.history_response(std::env::args().nth(1).unwrap().parse().unwrap());').replace('p.debug_mask = std::env::args().nth(1).unwrap().parse().unwrap();','p.no_case = std::env::args().nth(2).unwrap()=="1";')
(lab/'examples/gap5.rs').write_text(a)
subprocess.run(['cargo','build','--release','--features','live','--locked','--offline','--example','gap5'],cwd=lab,check=True)
exe=lab/'target/release/examples'/('gap5.exe' if sys.platform=='win32' else 'gap5')
def db(x):return 10*np.log10(1e-30+np.mean(x*x,dtype=float))
def run(mask):
 events=[];t=0;keys=[]
 for v in (38,76,115):
  for k in (33,48,55,57,60,62,65,68,69,70,71,72,73,84):
   t+=4800;keys.append((k,v,t))
   events.extend([(t,144,k,v),(t+36000,128,k,64)])
   t+=72000
 events.append((t+576,0,0,0))
 z=''.join(' '.join(map(str,row))+'\n' for row in events)
 x,y=[np.frombuffer(subprocess.check_output([exe,str(mask),j],input=z.encode()),'<f4').reshape(-1,2)[576:] for j in ['0','1']]
 assert np.isfinite(x+y).all() and max(abs(x).max(),abs(y).max())<.95
 with (d/f'Case{mask}.csv').open('w',newline='') as fp:
  w=csv.writer(fp);w.writerow('mask key v start_ms end_ms fullDB noCaseDB diffRelDB peakDiffHz monoDB'.split())
  for k,v,t in keys:
   for i,j in [(0,35),(35,180),(180,650),(750,1000)]:
    a,b=x[t+48*i:t+48*j],y[t+48*i:t+48*j]
    sp=np.sum(abs(np.fft.rfft((a-b)*np.hanning(len(a))[:,None],axis=0))**2,axis=1)
    w.writerow([mask,k,v,i,j,db(a),db(b),db(a-b)-db(a),np.argmax(sp)*48000/len(a) if sp.max()>0 else '',db(a.mean(1))-db(a)])
 subprocess.run([sys.executable,str(p/'nocturne-response/research/strike5/pedal.py'),str(d),str(mask)],check=True)
from concurrent.futures import ThreadPoolExecutor
with ThreadPoolExecutor(2) as pool:list(pool.map(run,[15,31]))
