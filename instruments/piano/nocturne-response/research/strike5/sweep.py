from pathlib import Path
import  subprocess,sys, csv
import numpy as np
import json
w=o=Path(sys.argv[1]).resolve()
w.mkdir(parents=True)
p=Path(__file__).resolve().parents[3]
def taps(t,key=68,v=76,d=3.5,off=64):
 return [(t,(144,key,v)),(t+d,(128,key,off))]
def bands(x,t,k,nh=6):
 i=round(48000*t);v=x[i:i+9600]
 s=np.fft.rfft(v*np.hanning(9600)[:,None],axis=0)/4800
 power=(abs(s)**2).sum(1);f=440*2**((k-69)/12);hz=np.arange(len(s))*5
 return np.array([10*np.log10(1e-30+power[abs(hz-j*f)<min(.4*f,11+.075*f)].sum()) for j in range(1,nh+1)])
lab=w/'sweep'

import io, zipfile
archive=subprocess.check_output(['git','-C',str(p.parents[1]),'archive','--format=zip','02d01c0:instruments/piano/physics'])
with zipfile.ZipFile(io.BytesIO(archive)) as z:
 z.extractall(lab)
(lab/'examples').mkdir(exist_ok=True)
src=lab/'src/live.rs'
s=subprocess.check_output(['git','-C',str(p),'show','02d01c0:instruments/piano/physics/src/live.rs']).decode()
s=s.replace('    history: u8,','    history: u8,\n    pub knobs: [f64; 8],').replace('            history: 0,','            history: 0,\n            knobs: [0.; 8],')
s=s.replace('let w = h.w2[3].sqrt();','''for i in 3..6 {
                        h.damping[i] *= 1. - plain * self.knobs[if i==3 {1} else {2}];
                    }
                    let w = h.w2[3].sqrt();''')
s=s.replace('0.035 * stretch + 0.00015 * w','self.knobs[3] * stretch + self.knobs[4] * w').replace('self.dt * 1.6 * plain','self.dt * self.knobs[0] * plain').replace('0.17 * plain','self.knobs[5] * plain').replace('0.56 * plain','self.knobs[6] * plain').replace('if x > 0. {','if x > 0. && j == 0 {')
s=s.replace('b.aperture[1] * b.delta[3]','b.aperture[1] * (b.delta[3] + self.knobs[7] as f32 * b.fourth[1])')
src.write_text(s)
a=(p/'nocturne-response/research/pedal4/brake.rs').read_text().replace('p.string_response(true);','p.history_response(15);').replace('p.debug_mask = std::env::args().nth(1).unwrap().parse().unwrap();','p.knobs = std::env::args().skip(1).map(|v|v.parse::<f64>().unwrap()).collect::<Vec<_>>().try_into().unwrap();')
(lab/'examples/probe5.rs').write_text(a)
subprocess.run(['cargo','build','--release','--features','live','--offline','--example','probe5'],cwd=lab,check=True)
import concurrent.futures
cases=[[0,0,0,0,0,0,0,0],[0,.24,.22,0,0,0,.55,0],[.36,.28,.22,.035,.00008,.05,.65,0],[.62,.30,.27,.012,.00005,.05,.5,.32],[.42,.37,.3,.016,.000065,.04,.6,.45],[.95,.34,.26,.008,.00005,.06,.55,.38],[.85,.28,.24,.015,.00006,.05,.65,-.5],[.5,.23,.25,.02,.00006,.05,.5,.65]]
def run(j):
 params=cases[j]
 seq=[];t=.15
 keys=[68,71,60,62,55,57,65,69,70,72]
 for k in keys:
  seq+=taps(t,k,76,3.25);t+=3.95
 z='\n'.join(' '.join(map(str,[round(tt*48000),*e])) for tt,e in seq)+f'\n{round(t*48000)} 0 0 0\n'
 raw=subprocess.check_output([lab/'target/release/examples'/('probe5.exe' if sys.platform=='win32' else 'probe5'),*map(str,params)],input=z.encode())
 x=np.frombuffer(raw,dtype='<f4').reshape(-1,2)[576:]
 t=.15
 rows=[]
 for k in keys:
  a=bands(x,t,k);b=bands(x,t+2.9,k)-a
  tr=np.array([bands(x,t+u*.1,k)-a for u in range(1,31)])
  rows.append([j,k,*a,*b,*np.min(tr,axis=0)])
  t+=3.95
 np.save(w/f'screen{j}.npy',x)
 print(j, np.round(np.array(rows)[:2,8:14],1).tolist(),flush=True)
 return rows
with concurrent.futures.ThreadPoolExecutor(4) as pool:
 rows=sum(pool.map(run,range(len(cases))),[])
with (o/'Screen.csv').open('w',newline='') as f:
 a=csv.writer(f);a.writerow(['case','key']+[f'{v}{i}' for v in ['a','d','min'] for i in range(1,7)]);a.writerows(rows)
(w/'cases.json').write_text(json.dumps(cases))
