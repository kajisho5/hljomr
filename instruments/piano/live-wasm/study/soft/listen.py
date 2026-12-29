"""Report only scalar measures. Reuse the room's right microphone and onset detector."""
import csv,json,sys,tempfile,subprocess
from pathlib import Path
from concurrent.futures import ThreadPoolExecutor
import numpy as np
root=Path(__file__).resolve().parent
sys.path.insert(0,str(root.parent/'decay'))
from run import inspect,reliable,NAMES,LAYERS
times=[20,100,200,320,440,560,680,800,880,1000,1120,1240,1360,1480,1600,1720,1840,1960,2080,2200]
def bands(k,x,r,start):
    f=440*2**((k-69)/12)
    n=round(.16*r)
    starts=np.rint((np.array(times)+start)*r/1000).astype(int)
    frames=x[starts[:,None]+np.arange(n)]
    # One Hz bins, same fundamental mask as experiment 1000.
    p=abs(np.fft.rfft(frames*np.hanning(n),r))**2
    def power(a,b):return 10*np.log10(np.maximum(p[:,round(a):round(b)].sum(axis=1),1e-32))
    base=power(.96*f,1.06*f)
    upper=power(1.5*f,20000)
    return np.round(np.r_[base[1:]-base[0],(upper-base)[:5],(power(2.5*f,20000)-base)[:5]],4)
def recorded(p):
    k,v=p
    src=lib/f'Piano.{LAYERS[v]}.{NAMES[k%12]}{k//12-1}.aiff'
    b=subprocess.check_output(['ffmpeg','-v','error','-threads','1','-i',src,'-t','7','-ac','2','-ar','44100','-f','f32le','-'])
    x=np.frombuffer(b,'<f4').reshape(-1,2)[:,1]
    return [k+924,k,v,1,1,*bands(k,x,44100,float(valid[p]['start']))]
def render(rows):
    raw=subprocess.check_output(['node',root/'strike.cjs',wasm,model,'900'],
        input=json.dumps([[k,v,a,b,1,-1] for i,k,v,a,b in rows]).encode())
    mic=subprocess.check_output(['node',cap,'duet','close'],input=raw)
    out=[]
    for row,y in zip(rows,np.frombuffer(mic,'<f4').reshape(len(rows),115200,2)):
        k=row[1]
        x=y[:,1].astype(float)
        out.append([*row,*bands(k,x,48000,inspect(x,48000,k)[9])])
    return out
def jobs():
    if model=='duplex':
        for k,v in keys:
            if k in [78,86,91,96]:yield [k+924,k,v,1,1]
    elif model=='loss':
        for j,a in enumerate([.54,.72,.88,1,1.25,1.6]):
            for i,b in enumerate([.55,.8,1,1.5]):
                for k in [79,85,89,91,92,95,100,104]:
                    yield [1033+j*4+i,k,38,a,b]
    elif model in ('color','felt','filter'):
        for k,v in keys:
            if model in ('felt','filter') and (k not in [78,83,86,88,91,96] or v==38):continue
            if model=='color' and (k not in [78,80,82,86,87,91,93,96,98,101,103,106] or v==76):continue
            for j,(a,b) in enumerate([(.48,.48),(.72,.72),(1,.45),(1,1),(1.45,1),(1.9,1.35)]):
                if model=='filter':a,b=[(1,1),(1,1.35),(1,1.9),(1,2.8),(.72,1.9),(.48,2.8)][j]
                yield [1057+6*((k-77)//8)+j,k,v,a,b]
    else:
        for k,v in keys:yield [k+924,k,v,1,1]
if __name__=='__main__':
    model,path,source=sys.argv[1:]
    valid=reliable()
    keys=sorted(p for p in valid if p[0]>=77)
    writer=csv.writer(sys.stdout,lineterminator='\n')
    writer.writerow('id key v a b'.split()+['f'+str(t) for t in times[1:]]+
                    [s+str(t) for s in ['u','h'] for t in times[:5]])
    with ThreadPoolExecutor(3) as pool,tempfile.TemporaryDirectory() as work:
        if model=='ref':
            lib=Path(path)
            writer.writerows(pool.map(recorded,keys))
        else:
            wasm=path
            src=Path(source).resolve()
            cap=Path(work)/'room.cjs'
            cap.write_text(src.read_text().replace('const n = 57600;','const n = 115200;')
                           .replace('__dirname',json.dumps(str(src.parent))))
            rows=list(jobs())
            for group in pool.map(render,[rows[i:i+12] for i in range(0,len(rows),12)]):
                writer.writerows(group)
                sys.stdout.flush()
