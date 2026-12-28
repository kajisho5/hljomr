"""2.4 s monitor. Use the same private room, changing only its buffer length."""
from run import *
import run
import tempfile

def windows(k,x,r,start):
    f=440*2**((k-69)/12)
    n=round(.16*r)
    window=np.hanning(n)
    energy=[]
    for offset in [20,100,200,320,440,560,680,800,880,1000,1120,1240,1360,1480,1600,1720,1840,1960,2080,2200]:
        j=round((start+offset)*r/1000)
        y=x[j:j+n]
        assert len(y)==n
        a=abs(np.fft.rfft(window*y,r))**2
        energy.append((offset,a[round(.96*f):round(1.06*f)].sum(),a.sum()))
    base=energy[0]
    for t,e,s in energy:
        yield t,round(10*np.log10(max(e,1e-32)/base[1]),4),round(10*np.log10(max(e,1e-32)/s),4)

def collect():
    ix=[(k,v) for k in [91,92] for v in [38,76,115]]
    valid=reliable()
    out=csv.writer(sys.stdout,lineterminator='\n')
    out.writerow('id key v source release_ms start_ms fundamental_db share_db'.split())
    for i,(k,v) in enumerate(ix):
        src=lib/f'Piano.{LAYERS[v]}.{NAMES[k%12]}{k//12-1}.aiff'
        b=subprocess.check_output(['ffmpeg','-v','error','-threads','1','-i',src,'-t','7','-ac','2','-ar','44100','-f','f32le','-'])
        x=np.frombuffer(b,'<f4').reshape(-1,2)[:,1]
        for row in windows(k,x,44100,float(valid[k,v]['start'])):
            out.writerow([907+i,k,v,'ref','unknown',*row])
    def test(job):
        model,wasm,off=job
        rows=[[907+i,k,v,1,1,1,off] for i,(k,v) in enumerate(ix)]
        raw=subprocess.check_output(['node',root/'strike.cjs',wasm,model,'900'],
            input=json.dumps([r[1:] for r in rows]).encode())
        mic=subprocess.check_output(['node',run.capsule,'duet','close'],input=raw)
        data=np.frombuffer(mic,'<f4').reshape(len(rows),115200,2)
        result=[]
        for r,y in zip(rows,data):
            x=y[:,1].astype(float)
            start=inspect(x,48000,r[1])[9]
            for row in windows(r[1],x,48000,start):
                result.append([*r[:3],model,'held' if off<0 else 400,*row])
        return result
    with ThreadPoolExecutor(2) as pool:
        for rows in pool.map(test,[(m,p,off) for m,p in zip(['900','1000'],sys.argv[3:]) for off in [-1,150]]):
            out.writerows(rows)
if __name__=='__main__':
    lib=Path(sys.argv[1])
    cap=Path(sys.argv[2]).resolve()
    js=cap.read_text().replace('const n = 57600;','const n = 115200;').replace('__dirname',json.dumps(str(cap.parent)))
    assert 'const n = 115200;' in js
    with tempfile.TemporaryDirectory() as work:
        run.capsule=Path(work)/'long.cjs'
        run.capsule.write_text(js)
        collect()
