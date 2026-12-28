"""Inspect adjacent recordings after alignment, independent of file names."""
from probes import by_note,root,sys,subprocess,csv,np,Path,LAYERS,NAMES
from scipy.signal import correlate,find_peaks
from concurrent.futures import ThreadPoolExecutor
def take(kv):
    k,v=kv
    src=folder/f'Piano.{LAYERS[v]}.{NAMES[k%12]}{k//12-1}.aiff'
    b=subprocess.check_output(['ffmpeg','-v','error','-threads','1','-i',src,'-t','7','-ac','2','-ar','44100','-f','f32le','-'])
    i=round(float(ref[kv]['start'])*44.1)
    x=np.frombuffer(b,'<f4').reshape(-1,2)[i:i+44100].astype(float)
    assert len(x)==44100
    return x
def peaks(x):
    a=abs(np.fft.rfft(x*np.hanning(len(x)),176400))
    p=find_peaks(a[:80000],distance=64)[0]
    return list(p[np.argsort(-a[p])[:6]]/4)
def check(kv):
    k,v=kv
    x=takes[kv]
    choices=[(k-1,v),(k+1,v),(k,38),(k,76),(k,115)]
    def sim(y):
        return [round(max(correlate(a,b))/np.linalg.norm(a)/np.linalg.norm(b),6) for a,b in zip(x.T,y.T)]
    best=max((min(c),j,t,*c) for j,t in choices if (j,t)!=kv and (j,t) in takes for c in [sim(takes[j,t])])
    return [k,v,*best,*peaks(x[:,int(k>=60)])]
if __name__=='__main__':
    ref=by_note('ref.csv')
    folder=Path(sys.argv[1])
    with ThreadPoolExecutor(3) as pool:
        takes=dict(zip(ref,pool.map(take,ref)))
        out=csv.writer(sys.stdout,lineterminator='\n')
        out.writerow('key v min_corr other_key other_v corr_L corr_R peak1 peak2 peak3 peak4 peak5 peak6'.split())
        out.writerows(pool.map(check,ref))
