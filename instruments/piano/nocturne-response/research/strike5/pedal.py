"""Post-test of gap.py at zero displacement coefficient. All events in 48 kHz frames."""
from pathlib import Path
import csv,subprocess,sys,numpy as np
d=Path(sys.argv[1])
mask=int(sys.argv[2])
bin=d/'physics/target/release/examples'/('gap5.exe' if sys.platform=='win32' else 'gap5')
def render(key,cc,off,extra):
 events=[(0,176,64,cc),(1200,144,key,76),(10800,128,key,off),(26400,176,64,0),(39800,0,0,0)]+extra
 z='\n'.join(' '.join(map(str,e)) for e in sorted(events))+'\n'
 y=np.frombuffer(subprocess.check_output([bin,str(mask),'0'],input=z.encode()),dtype='<f4')[1152:].reshape(-1,2)
 assert np.isfinite(y).all() and abs(y).max()<.95
 return y
def db(y):return 10*np.log10(np.mean(y*y,dtype=float)+1e-30)
with (d/f'Pedal{mask}.csv').open('w',newline='') as f:
 wr=csv.writer(f);wr.writerow('mask key cc64 off variant early release after before_up after_up tail max_delta'.split())
 for k in [55,68]:
  ref={}
  for cc,off,v,x in ([(i,64,'plain',[]) for i in range(128)]+[(127,i,'speed',[]) for i in [1,127]]+[(127,64,'repedal',[(28000,176,64,127),(34600,176,64,0)]),(0,64,'sostenuto',[(9500,176,66,127),(26401,176,66,0)]),(0,64,'una',[(900,176,67,127)])]):
   y=render(k,cc,off,x)
   if v=='plain':ref[cc]=y
   wr.writerow([mask,k,cc,off,v,*[db(y[j:j+2400]) for j in [2400,10800,15600,24000,26400,36000]],abs(y-ref[cc]).max()])
  print(mask,k,flush=True)
