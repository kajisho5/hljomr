"""Numerical comparisons only. No PCM files written."""
import csv,sys,subprocess,json
from pathlib import Path
from concurrent.futures import ThreadPoolExecutor
import numpy as np
root=Path(__file__).resolve().parent
sys.path.insert(0,str(root.parent/'paths'))
from tone import levels, reliable, NAMES, LAYERS
from measure import inspect, notes

def capture(job):
    model,block,rows=job
    raw=subprocess.check_output(['node',root/'strike.cjs',wasm,model,str(block)],
        input=json.dumps([r[1:] for r in rows]).encode())
    assert len(raw)==len(rows)*block*128*12
    mic=subprocess.check_output(['node',capsule,'duet','close'],input=raw)
    return np.frombuffer(mic,'<f4').reshape(len(rows),block*128,2)

def score(job):
    model,block,rows=job
    results=[]
    for r,y in zip(rows,capture(job)):
        for side in [0,1]:
            k=r[1]
            x=y[:,side].astype(float)
            a=inspect(x,48000,k)
            assert a is not None
            results.append([*r,'LR'[side],*a[:6],*levels(x,48000,k,a[9])[:3]])
    return results

def run(mode):
    rows=[]
    if mode=='grid':
        for i,loss in enumerate([.42,.62,.82,1,1.25,1.55]):
            for j,width in enumerate([.38,.65,.85,1,1.22,1.55]):
                for k in [91,92]:
                    for vel in [38,115]:
                        rows.append([913+i*6+j,k,vel,loss,width,1,-1])
    elif mode=='gain':
        for i,keys in enumerate([[78,81,83,85],[86,89,92,94],[95,96,98,99],[101,103,106,108]]):
            for j,gain in enumerate([.5,.75,1,1.35,1.85,2.6]):
                for k in keys:
                    for vel in [38,115]:
                        rows.append([949+i*6+j,k,vel,1,1,gain,-1])
    elif mode=='all':
        rows=[[999,k,v,1,1,1,-1] for k,v in notes]
    else:
        raise ValueError(mode)
    jobs=[('1000' if mode=='all' else 'probe',450,rows[i:i+16]) for i in range(0,len(rows),16)]
    writer=csv.writer(sys.stdout,lineterminator='\n')
    writer.writerow('id key v loss split gain off side upper attack body late tail rms f200 f440 f880'.split())
    with ThreadPoolExecutor(3) as pool:
        for data in pool.map(score,jobs):
            writer.writerows(data)
            sys.stdout.flush()

if __name__=='__main__':
    mode,wasm,capsule=sys.argv[1:]
    run(mode)
