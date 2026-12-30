from pathlib import Path
import shutil,sys,subprocess as sp,concurrent.futures as cf,csv,numpy as np
# EXP-PNO-1774. Run with Python 3, NumPy and stable Rust. Only a private copy is instrumented.
import tempfile,os
src=Path(__file__).resolve().parents[2]/'physics'
tmp=tempfile.TemporaryDirectory()
d=Path(tmp.name)
driver=r'''use nocturne_physics::live::Live;
use std::io::{BufWriter,Write};
fn main(){
 let a:Vec<_>=std::env::args().collect();let inputs=std::fs::read_to_string(&a[1]).unwrap();
 let mut p=Live::new(48000,2.,1.).unwrap(); p.resonant_response(true);for (i,u) in a[3..].iter().enumerate(){p.test[i]=u.parse().unwrap();}assert!(p.prepare_profile(1761));p.reset();assert!(p.action(0.,0.,0.25));
 let mut out=BufWriter::with_capacity(1<<20,std::fs::File::create(&a[2]).unwrap());
 let mut n=0;
 for s in inputs.lines(){
 let row:Vec<usize>=s.split_whitespace().map(|u|u.parse().unwrap()).collect();
 while n<row[0]{
 let mut y=[[0.;3];32];let l=(row[0]-n).min(32);p.process(&mut y[..l]);
 for q in &y[..l] {for v in [(q[0]+0.68*q[1]+0.86*q[2])*7.15f32,(q[1]+0.68*q[0]+0.86*q[2])*7.15f32]{out.write_all(&v.to_le_bytes()).unwrap();}}
 n+=l;
 }
 let k=row[2] as u8;let v=row[3] as u8;
 match row[1] {144=>{assert!(p.score_on(k,v));},128=>p.score_release(k,v),176=>p.control(k,v),_=>()}
 }
}'''
(d/'src').mkdir(parents=True,exist_ok=True)
shutil.copytree(src/'src',d/'physics/src',dirs_exist_ok=True)
(d/'physics/Cargo.toml').write_text((src/'Cargo.toml').read_text().split('[[example]]')[0])
(d/'Cargo.toml').write_text('''[package]
name="k2"
version="0.1.0"
edition="2024"
[dependencies]
nocturne-physics={path="physics",features=["live"]}
''')
p=d/'physics/src/live.rs'
s=p.read_text().replace('    coupled: bool,','    pub test: [f64;4],\n    coupled: bool,').replace('            coupled: false,','            test: [0.;4],coupled: false,')
s=s.replace('{ 0.445 }','{ self.test[0] }').replace('self.dt * 0.85 * region','self.dt * self.test[1] * region').replace('0.29 * weight as f32','self.test[2] as f32 * weight as f32')
s=s.replace('let free = full','let free = false && full')
s=s.replace('let mut direct = b.radiation * v + bridge_sound;','''let mut direct = b.radiation * v + bridge_sound;
                if self.test[3] != 0. && b.board_gain != 0. {
                    let mut a = 0.;
                    for h in 4..14 {
                        let hz = b.frequency[h] / (2. * PI);
                        let proj = (hz/(hz+2000.) * (1. - ease((hz-9000.)/5000.))) as f32;
                        a += (if h%2==0 {1.} else {-1.}) * b.delta[h] * proj;
                    }
                    direct += b.radiation * self.test[3] as f32 * a;
                }''')
p.write_text(s)
(d/'src/main.rs').write_text(driver)
os.environ['CARGO_TARGET_DIR']=str(d/'target')
assert 'self.test[2]' in s and 'self.test[0]' in s and 'self.test[1]' in s and 'let free = false' in s
sp.run(['cargo','build','--release','--quiet','--manifest-path',str(d/'Cargo.toml')],check=True)
notes=[(n,76) for n in [48,57,60,65,67,68,69,70,71,72,73,74,76]]+[(n,v) for n in [48,60,68,71] for v in [38,115]]
sr=48000; L=sr*2
(d/'events.txt').write_text(''.join(f'{i*L} 144 {n} {v}\n{i*L+72000} 128 {n} 64\n' for i,(n,v) in enumerate(notes))+str(len(notes)*L)+' 0 0 0\n')
def run(row):
 name,*params=row.split()
 path=d/(name+'.raw')
 sp.run([str(d/('target/release/k2.exe' if os.name=='nt' else 'target/release/k2')),str(d/'events.txt'),str(path),*params],check=True)
 x=np.fromfile(path,'<f4').reshape(-1,2)[576:]
 assert np.isfinite(x).all()
 def db(t):
  a=round(t*sr)
  return 10*np.log10(np.mean(x[a:a+7680]**2,dtype='d')+1e-24)
 res=[]
 for i,(n,v) in enumerate(notes):
  t=2*i; w=x[i*L+1536:i*L+9216]
  g=np.sum(abs(np.fft.rfft(w*np.hanning(len(w))[:,None],axis=0))**2,axis=1)
  res.append([name,n,v,*[round(float(r),4) for r in (db(t+.032),db(t+.32)-db(t+.032),db(t+.92)-db(t+.032),10*np.log10(g[304:].sum()/g.sum()),np.max(abs(x[i*L:i*L+72000]))) ]])
 print(name,res[8],res[-2],flush=True)
 return res
with cf.ThreadPoolExecutor(4) as pool,open(sys.argv[1],'x',newline='') as f:
 c=csv.writer(f,lineterminator="\n"); c.writerow('trial midi velocity early_dB change400 change1000 HF1900 peak'.split())
 for z in pool.map(run,['Zero 0 0 0 0','Split .445 0 0 0','Slip .445 .85 0 0','Bridge 0 0 .29 0','Full .445 .85 .29 0','Light .36 .4 .07 0','Air1 .36 .4 .07 .15','Air2 .36 .4 .07 .45','Air3 .36 .4 .07 1']):c.writerows(z)
