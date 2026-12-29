"""Background in matched 80 ms half-windows. Unknown where the lead-in is short."""
from listen import *
sys.path.insert(0,str(root.parent/'paths'))
import review
def measure(p):
    k,v=p
    f=440*2**((k-69)/12)
    x=review.original(k,v)
    onset=round(float(valid[p]['start'])*44.1)
    n=3528
    def energy(i):
        y=x[i:i+n]
        z=abs(np.fft.rfft(y*np.hanning(n),44100))**2
        return np.array([z[round(.96*f):round(1.06*f)].sum(),z[round(1.5*f):20000].sum()])
    bg=[energy(i-n) for i in range(onset-882,n-1,-n)][:4]
    contrast=[]
    for ms in times:
        i=round(onset+ms*44.1)
        level=(energy(i)+energy(i+n))*.5
        contrast.append(np.round(10*np.log10(level/np.maximum(np.median(bg,axis=0),1e-28)),3)
                        if bg else ['',''])
    return [k+924,k,v,len(bg),*[x[0] for x in contrast[1:]],*[x[1] for x in contrast[:5]]]
if __name__=='__main__':
    review.folder=Path(sys.argv[1])
    valid=reliable()
    w=csv.writer(sys.stdout,lineterminator='\n')
    w.writerow('id key v windows'.split()+['f'+str(t) for t in times[1:]]+['u'+str(t) for t in times[:5]])
    with ThreadPoolExecutor(2) as pool:
        w.writerows(pool.map(measure,sorted(p for p in valid if p[0]>=77)))
