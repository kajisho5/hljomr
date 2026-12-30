"""EXP-PNO-1809. Offline test. Add mass-weighted partners to H4 through H6.
Predict faster early loss with a slower return, reject extra spectral holes.
Monitor 1/2/3 s, adjacent notes, mono and weak vs hard; no production setting.
Run with NumPy and a release Rust toolchain, in a new output directory.
"""
from pathlib import Path
import csv, shutil, subprocess, sys
import numpy as np
# argv[2] is instruments/piano at commit 44a55e4. Never patch a dirty tree.
p=Path(sys.argv[2]).resolve()
assert 'partner_x:' not in (p/'physics/src/live.rs').read_text()
series=sys.argv[3]
assert series in ('x','f','z','u','m')

d=Path(sys.argv[1]).resolve()
d.mkdir(parents=True)
lab=d/'physics'
shutil.copytree(p/'physics',lab,ignore=shutil.ignore_patterns('target','.git'))
src=lab/'src/live.rs'
s=src.read_text()
s=s.replace('    fourth: [f32; 2],','    fourth: [f32; 2],\n    wings: [[f32;4];3],\n    link5: f32,')
s=s.replace('    history: u8,','    history: u8,\n    pub test5: [f64;7],').replace('            history: 0,','            history: 0,\n            test5: [0.;7],')
s=s.replace('&& flight::pack(', '&& false && flight::pack(')
s=s.replace('                    let w = h.w2[3].sqrt();','''                    let [rate, decay, offset, _, scale, mass, _] = self.test5;
                    b.link5 = (-mass/(1.+mass) * (-(1.+1./mass) * self.dt * rate * plain).exp_m1()) as f32;
                    for j in 0..3 {
                        let u = h.w2[j+3].sqrt();
                        if u*self.dt < 2.8 && u>0. && rate>0. {
                            h.damping[j+3] *= 1. + (scale-1.)*plain;
                            b.wings[j][2]=(4.*(0.5*u*(1.+offset)*self.dt).sin().powi(2)) as f32;
                            b.wings[j][3]=(2.*self.dt*(decay+HI*ease((u/(2.*PI)-2150.)/920.)+LO*(1.-ease((u/(2.*PI)-1750.)/550.)))) as f32;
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
                        let slip=slip/self.test5[5] as f32;let a= -g*x;
                        let v=(v+slip)+(a-(r+loss*b.pad[j+3])*((v+slip)+0.5*a));
                        b.wings[j][0]=x+v;
                        b.wings[j][1]=v;
                        extra[j]=v*self.test5[3] as f32;
                    }
                }
                if b.fourth_link != 0. && b.link5==0. {''')
s=s.replace('0.45 * b.fourth[1]', '0.45 * b.fourth[1] + extra[0]').replace('0.64 * b.delta[4]', '0.64 * (b.delta[4]+extra[1])').replace('0.45 * b.delta[5]', '0.45 * (b.delta[5]+extra[2])')
s=s.replace('HI*ease',dict(x='0.',f='0.92',z='0.66',u='0.66',m='0.66')[series]+'*ease').replace('LO*(',('0.20' if series=='u' else '0.')+'*(')
if series=='m':
 s=s.replace('    link5: f32,','    link5: f32,\n    memory6: [f32;3],')
 s=s.replace('b.fourth = [0.; 2];','b.fourth = [0.; 2]; b.memory6=[0.;3];')
 s=s.replace('let slip=if in_contact {0.} else {b.link5*(b.delta[j+3]-v)};', '''// Maxwell load. z is relative speed filtered by the relaxation time.
                        // Midpoint update with the two masses, no output-side filter.
                        let dt=self.dt as f32;
                        let z=b.memory6[j];
                        let drag_rate=if in_contact {0.} else {b.link5/dt};
                        let rel=if in_contact {0.} else {b.delta[j+3]-v};
                        let a=0.5*dt/self.test5[6] as f32;
                        let mid=(z+a*rel)/(1.+a*(1.+0.5*dt*drag_rate*(1.+1./self.test5[5] as f32)));
                        b.memory6[j]=2.*mid-z;
                        let slip=dt*drag_rate*mid;''')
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
# Resistance, partner amplitude loss, relative frequency offset, pickup, primary loss scale, mass ratio.
cases={
'x':[[0,0,0,0,1,1],[3.5,.32,.00004,-.55,1.45,1],[7,.27,.00003,-.2,1,2],[9,.35,.000035,-.35,1,2.5],[5,.3,.00004,0,1.15,2],[10,.32,.00004,-.2,1.15,3],[6,.4,.000022,-.2,1.2,1.6],[4,.4,.000025,-.4,1,2],[8,.55,.00004,-.3,1.25,2.5],[12,.6,.00006,-.5,1.15,2],[3,.3,.000015,-.3,1,1.6],[7,.42,.00009,-.1,1.1,2]],
'f':[[4.8,.32,.00004,0,1.12,2],[5,.34,.00005,-.20,1.08,2],[5.5,.32,.00004,-.18,1.05,2.4],[4.2,.42,.00003,-.12,1.1,1.8],[5,.38,.000035,-.28,1.10,1.85]],
'z':[[7,.42,.00009,-.1,1.1,2],[5,.40,.000065,-.1,1.08,1.8],[6,.4,.000075,-.15,1.12,1.8],[4.5,.40,.000045,-.12,1.05,1.9],[5.4,.40,.00006,0,1.1,1.75]],
'u':[[7,.42,.00009,-.1,1.1,2],[4.2,.42,.00009,-.10,1.10,2],[3.2,.42,.00009,-.25,1.10,2],[4.5,.42,.00009,.05,1.08,2.5]],
'm':[[7,.42,.00009,-.1,1.1,2,22e-6],[7,.42,.00009,-.1,1.1,2,46e-6],[7,.42,.00009,-.1,1.1,2,79e-6],[7,.42,.00009,-.1,1.1,2,125e-6]],
}[series]
if series!='m':cases=[case+[0.] for case in cases]
def measure(x):
 data=[]
 for k,v,t in notes:
  y=x[t:t+9600]
  for j in range(7 if v==76 else 1):
   a=t+(j*24000-4800 if j else 0)
   P=np.sum(abs(np.fft.rfft(x[a:a+9600]*np.hanning(9600)[:,None],axis=0)/4800)**2,1)
   f=440*2**((k-69)/12);hz=np.arange(len(P))*5
   for h in range(1,7):
    dist=abs(hz-h*f);mask=dist<min(.4*f,11+.075*f)
    db=10*np.log10(1e-30+P[mask].sum())
    snr=db-10*np.log10(1e-30+np.median(P[(dist>65)&(dist<145)])*mask.sum())
    data.append([k,v,j/2 if j else .1,h,db,snr,int(db>-110 and snr>18)])
 return np.array(data)
def run(i):
 a=subprocess.check_output([lab/'target/release/examples'/('exchange.exe' if sys.platform=='win32' else 'exchange'),*map(str,cases[i])],input=z.encode())
 x=np.frombuffer(a,dtype='<f4').reshape(-1,2)[576:]
 assert np.isfinite(x).all() and np.max(abs(x))<.95
 np.savetxt(d/f'x{i}.csv',measure(x),delimiter=',',header='key,v,t,h,dB,snr,ok',comments='')
 if series in ('u','m'):
  np.save(d/f'att{i}.npy',np.stack([x[t+1536:t+9216] for k,v,t in notes]))
  np.save(d/f'hold{i}.npy',x[:192000])
 print(i,abs(x).max(),flush=True)
if __name__=='__main__':
 import concurrent.futures
 with concurrent.futures.ThreadPoolExecutor(5) as pool:list(pool.map(run,range(len(cases))))
