"""EXP-PNO-1803. Offline test. Add equal-mass partners to H4 through H6.
Predict faster early loss with a slower return, reject extra spectral holes.
Monitor 1/2/3 s, adjacent notes, mono and weak vs hard; no production setting.
Run with NumPy and a release Rust toolchain, in a new output directory.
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
s=s.replace('    fourth: [f32; 2],','    fourth: [f32; 2],\n    wings: [[f32;4];3],\n    link5: f32,')
s=s.replace('    history: u8,','    history: u8,\n    pub test5: [f64;5],').replace('            history: 0,','            history: 0,\n            test5: [0.;5],')
s=s.replace('&& flight::pack(', '&& false && flight::pack(')
s=s.replace('                    let w = h.w2[3].sqrt();','''                    let [rate, decay, offset, _, scale] = self.test5;
                    b.link5 = (-0.5 * (-2. * self.dt * rate * plain).exp_m1()) as f32;
                    for j in 0..3 {
                        let u = h.w2[j+3].sqrt();
                        if u*self.dt < 2.8 && u>0. && rate>0. {
                            h.damping[j+3] *= 1. + (scale-1.)*plain;
                            b.wings[j][2]=(4.*(0.5*u*(1.+offset)*self.dt).sin().powi(2)) as f32;
                            b.wings[j][3]=(2.*self.dt*decay) as f32;
                        }
                    }
                    let w = h.w2[3].sqrt();''')
s=s.replace('            b.fourth = [0.; 2];','            b.fourth = [0.; 2];\n            for r in &mut b.wings { r[0]=0.;r[1]=0.; }')
s=s.replace('                if b.fourth_link != 0. {','''                let mut extra=[0f32;3];
                if b.link5>0. {
                    for j in 0..3 {
                        let [x,v,g,r]=b.wings[j];
                        if g==0. {continue;}
                        let slip=if in_contact {0.} else {b.link5*(b.delta[j+3]-v)};
                        b.delta[j+3]-=slip;
                        let a= -g*x;
                        let v=(v+slip)+(a-(r+loss*b.pad[j+3])*((v+slip)+0.5*a));
                        b.wings[j][0]=x+v;
                        b.wings[j][1]=v;
                        extra[j]=v*self.test5[3] as f32;
                    }
                }
                if b.fourth_link != 0. && b.link5==0. {''')
s=s.replace('0.45 * b.fourth[1]', '0.45 * b.fourth[1] + extra[0]').replace('0.64 * b.delta[4]', '0.64 * (b.delta[4]+extra[1])').replace('0.45 * b.delta[5]', '0.45 * (b.delta[5]+extra[2])')
src.write_text(s)
a=(p/'nocturne-response/research/pedal4/brake.rs').read_text().replace('p.string_response(true);','p.history_response(15);').replace('p.debug_mask = std::env::args().nth(1).unwrap().parse().unwrap();','p.test5 = std::env::args().skip(1).map(|v|v.parse::<f64>().unwrap()).collect::<Vec<_>>().try_into().unwrap();')
(lab/'examples/exchange.rs').write_text(a)
subprocess.run(['cargo','build','--release','--features','live','--locked','--offline','--example','exchange'],cwd=lab,check=True)
events=[];notes=[]
t=.15
for v in (76,38,115):
 for k in [68,71,60,62,57,55,48,65,69,70,72,73,76,84,96,33,36]:
  length=9 if v==76 and k in (68,71) else 3.5 if v==76 else .45
  notes.append((k,v,round(t*48000)))
  events.extend([(t,144,k,v),(t+length,128,k,64)])
  t+=length+(.85 if v==76 else .5)
z='\n'.join(' '.join(map(str,[round(t*48000),*e])) for t,*e in events)+f'\n{round(t*48000)+576} 0 0 0\n'
cases=[[0,0,0,0,1],[3.5,.32,.00004,-.55,1.45],[6,.45,.00002,-.70,1.40],[4,.70,.00012,-.25,1.30],[9,.50,.00003,-.60,1.40]]
def run(i):
 a=subprocess.check_output([lab/'target/release/examples'/('exchange.exe' if sys.platform=='win32' else 'exchange'),*map(str,cases[i])],input=z.encode())
 x=np.frombuffer(a,dtype='<f4').reshape(-1,2)[576:]
 assert np.isfinite(x).all() and np.max(abs(x))<.95
 np.save(d/f'x{i}.npy',x)
 print(i,abs(x).max(),flush=True)
import concurrent.futures
with concurrent.futures.ThreadPoolExecutor(4) as pool:list(pool.map(run,range(len(cases))))
