"""Separate the treble fundamental from low-frequency leakage and mic noise."""
from decompose import *
from measure import NAMES, LAYERS,subprocess
from concurrent.futures import ThreadPoolExecutor

def levels(x,r,k,start):
    i=round(start*r/1000)
    f=440*2**((k-69)/12)
    bands=[]
    for l,h in windows[1:]:
        y=x[i+round(r*l/1000):i+round(r*h/1000)]
        a=np.abs(np.fft.rfft(y*np.hanning(len(y)),r))**2
        bands.append([a[round(f*.96):round(f*1.06)].sum(),a[:70].sum(),a.sum()])
    b=np.maximum(1e-30,bands)
    return np.round(10*np.log10(np.r_[b[1:,0]/b[0,0],b[-1,:2]/b[-1,2],b[0,0]/b[0,2]]),4)

if __name__=='__main__':
    ref=reliable()
    path=Path(sys.argv[1])
    if path.is_dir():
        def get(p):
            k,v=p
            src=path/f'Piano.{LAYERS[v]}.{NAMES[k%12]}{k//12-1}.aiff'
            b=subprocess.check_output(['ffmpeg','-v','error','-threads','1','-i',src,'-t','7','-ac','2','-ar','44100','-f','f32le','-'])
            return levels(np.frombuffer(b,'<f4').reshape(-1,2)[:,1],44100,k,float(ref[p]['start']))
    else:
        x=np.memmap(path,mode='r',dtype='<f4',shape=(264,57600,2))
        from measure import notes
        with open(sys.argv[2]) as f:
            onset={(int(r['key']),int(r['v'])):float(r['start']) for r in csv.DictReader(f) if r['side']=='R'}
        def get(p):
            return levels(x[notes.index(p),:,1],48000,p[0],onset[p])
    with ThreadPoolExecutor(2) as pool:
        out=csv.writer(sys.stdout,lineterminator='\n')
        out.writerow('key v f200 f440 f880 f_share880 sub70_share880 f_share20'.split())
        ks=[p for p in ref if p[0]>=77]
        for p,y in zip(ks,pool.map(get,ks)):
            out.writerow([*p,*y])
