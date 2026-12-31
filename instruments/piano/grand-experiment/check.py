"""Offline dry-run matrix. EXE is a --cfg fine --cfg pair build.
Usage: python check.py EXE EMPTY_DIRECTORY [REFERENCE_DIRECTORY]
Optional private control: stereo little-endian f32 at 48k as Small-68-76.f32,
Small-Repeat.f32, etc.; see RESEARCH-07.md for timings. No network I/O."""
from pathlib import Path
import sys,csv,subprocess
sys.path.insert(0,str(Path(__file__).resolve().parents[1]/'chamber-reference/radiant'))
from metrics import read,features
import numpy as np

def main():
    exe=Path(sys.argv[1]).resolve()
    out=Path(sys.argv[2])
    out.mkdir(parents=True,exist_ok=False)
    opt='two+lever+steel+strain+brake+crown'
    groups=[[],[]]
    for key,t in [(68,'76'),(68,'Repeat'),(60,'Touch'),(68,'38'),(68,'115'),
                  (57,'76'),(60,'76'),(65,'76'),(69,'76'),(71,'76')]:
        target=groups[int(not t.isdigit())]
        suffix=f'{key}-{t}' if t.isdigit() else t
        if len(sys.argv)>3:
            for ref in ('Small','Live'):
                p=Path(sys.argv[3])/f'{ref}-{suffix}.f32'
                if p.exists():
                    target.append(dict(key=key,seq=t,model=ref,**features(read(p),key,t)))
        cases=['']
        if (key,t)==(68,'76'):
            cases+=['solo','noduplex','noaxial','nokey','nobed','open','lock','una','nokey+nobed']
        for case in cases:
            name=case or 'New'
            p=out/f'{name}-{suffix}.f32'
            with p.with_suffix('.txt').open('w') as log:
                subprocess.run([exe,p,'48000',str(key),t,opt+'+'+case,'0.78'],stdout=log,check=True)
            x=read(p)
            assert np.isfinite(x).all() and np.max(abs(x))>0
            target.append(dict(key=key,seq=t,model=name,**features(x,key,t)))
    for group,name in zip(groups,['notes','sequences']):
        with (out/(name+'.csv')).open('w',newline='') as f:
            w=csv.DictWriter(f,fieldnames=group[0].keys())
            w.writeheader()
            w.writerows(group)
if __name__=='__main__':main()
