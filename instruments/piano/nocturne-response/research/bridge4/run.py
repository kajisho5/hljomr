"""EXP-PNO-1783/88. Run inside the repository. Requires git, Cargo and NumPy."""
from pathlib import Path
from concurrent.futures import ThreadPoolExecutor
import csv, subprocess, tempfile, sys, os
import numpy as np

here=Path(__file__).resolve().parent
out=Path(sys.argv[1]).resolve()
out.mkdir(exist_ok=False)
scratch=tempfile.TemporaryDirectory()
d=Path(scratch.name)
prefix='instruments/piano/physics/'
rev='50144539bd010b1e3107c21634e2846027a4033c'
def git(*args):
    return subprocess.check_output(['git','-C',str(here.parents[4]),*args])
paths=git('ls-tree','-r','--name-only',rev,'--',prefix).decode().splitlines()
for f in paths:
    if f.startswith(prefix+'src/') or f==prefix+'Cargo.toml':
        dest=d/f[len(prefix):]
        dest.parent.mkdir(exist_ok=True,parents=True)
        dest.write_bytes(git('show',rev+':'+f))
subprocess.run(['git','apply',str(here/'isolation.patch')],cwd=d,check=True)
manifest = d/'Cargo.toml'
manifest.write_bytes(manifest.read_bytes().split(b'[[example]]')[0])
(d/'examples').mkdir()
(d/'examples/probe4.rs').write_bytes((here/'probe.rs').read_bytes())
subprocess.run(['cargo','build','--offline','--release','--features','live','--example','probe4','--target-dir',str(d/'target')],cwd=d,check=True)
exe=d/'target/release/examples'/('probe4.exe' if os.name=='nt' else 'probe4')
ks=[57,60,65,68,69,70,71,72,73]
seq=''.join(f'{i*216000} 144 {k} 76\n{i*216000+160800} 128 {k} 64\n' for i,k in enumerate(ks))+f'{len(ks)*216000} 0 0 0\n'
(d/'seq').write_text(seq)
params=[.36,0,.39,0,.19,.31,0,2.15,.79]
variants=dict(Timber={},FullLoss={2:0},Single={7:0},ZeroSplit={0:0},NoRail={8:0},Equal={4:0},Load={1:.23,3:1,6:.65},Slower={1:.17,3:.7,6:.37,4:.14},Width={0:.402,1:.12,3:1,6:.5,4:.12},Fast={1:.21,3:1.2,6:.86,4:.09,7:1.5})
def go(n):
 par=[str(variants[n].get(i,t)) for i,t in enumerate(params)]
 path=d/(n+'.bin')
 subprocess.run([str(exe),str(d/'seq'),str(path),*par],check=True)
 x=np.fromfile(path,'<f4').reshape(-1,2)[576:];assert np.isfinite(x).all()
 rows=[]
 for i,k in enumerate(ks):
  f=440*2**((k-69)/12);grid=np.arange(4801)*5;z=x[i*216000:]
  def pow(t):
   s=z[t:t+9600];p=(abs(np.fft.rfft(s*np.hanning(9600)[:,None],axis=0))**2).sum(1)
   return np.array([10*np.log10(p[abs(grid-f*h)<min(.4*f,11+.075*f)].sum()+1e-25) for h in [1,2,3]])
  rows.append([n,k,*par,*np.round(np.r_[pow(43200)-pow(0),pow(139200)-pow(0)],2)])
 print(n,rows[3][-3:],rows[6][-3:],flush=True)
 return rows
with open(out/'Isolation.csv','w',newline='') as f,ThreadPoolExecutor(2) as pool:
 w=csv.writer(f);w.writerow('model midi width extraH1 reduceH3 taper splitHz lossAux slope gamma radiation early1 early2 early3 late1 late2 late3'.split())
 for rows in pool.map(go,variants):w.writerows(rows)

ks=[48,52,55,57,60,62,65,67,68,69,71,73]
notes=[(k,v) for v in (38,76,115) for k in ks]
s=''.join(f'{i*48000} 144 {k} {v}\n{i*48000+22700} 128 {k} 64\n' for i,(k,v) in enumerate(notes))+f'{len(notes)*48000} 0 0 0\n'
(d/'softseq').write_text(s)
def run(pair):
 n,par=pair
 path=d/('felt'+n+'.bin')
 subprocess.run([str(exe),str(d/'softseq'),str(path),*'.36 0 .39 0 .19 .31 0 2.15 .79'.split(),*map(str,par)],check=True)
 x=np.fromfile(path,'<f4').reshape(-1,2)[576:]
 assert np.isfinite(x).all()
 out=[]
 for i,(k,v) in enumerate(notes):
  a=x[i*48000+1536:i*48000+9216];p=(abs(np.fft.rfft(a*np.hanning(len(a))[:,None],axis=0))**2).sum(1);f=440*2**((k-69)/12);g=np.fft.rfftfreq(len(a),1/48000)
  def lp(h):return 10*np.log10(p[abs(g-h*f)<min(.35*f,max(15,.016*f)*h)].sum()+1e-20)
  out.append([n,k,v,*np.round([lp(3)-lp(1),lp(2)-lp(1),10*np.log10(p[g>=1900].sum()/p.sum()),10*np.log10(np.mean(a*a))],4)])
 return out
with open(out/'Felt.csv','w',newline='') as file,ThreadPoolExecutor(2) as pool:
 w=csv.writer(file);w.writerow('case midi vel H3_H1 H2_H1 HF level'.split())
 for rows in pool.map(run,dict(Base=(0,0),Soft=(.34,0),Wide=(0,1.8),Both=(.34,1.8)).items()):w.writerows(rows);print(rows[0],flush=True)

with open(out/'Aperture.csv','w',newline='') as file,ThreadPoolExecutor(2) as pool:
 w=csv.writer(file);w.writerow('case midi vel H3_H1 H2_H1 HF level'.split())
 for rows in pool.map(run,dict(Base=(0,0,0),Mute=(0,0,-1),Aperture=(0,0,.085),Narrow=(0,0,.05)).items()):w.writerows(rows);print(rows[0],flush=True)
