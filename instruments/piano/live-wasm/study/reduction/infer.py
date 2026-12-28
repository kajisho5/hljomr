"""Missing-note targets and an audit, separate from the observed scores."""
from probes import by_note,rows,cols,np,sys,root,csv

def modal(k,peaks):
    # Wide enough to spot a one-semitone mismatch. Do not use this as tuning.
    cents=np.arange(-160,161,2)
    f=440*2**((k-69+cents[:,None,None]/100)/12)
    b=np.arange(0,0.00121,0.00001)
    n=np.rint(peaks/f)
    for _ in range(3):
        n=np.rint(peaks/f/np.sqrt(1+b[None,:,None]*n*n))
    mismatch=peaks-f*n*np.sqrt(1+b[None,:,None]*n*n)
    score=(1/(1+(mismatch/0.85)**2)).sum(2)
    i,j=np.unravel_index(score.argmax(),score.shape)
    return cents[i],round(b[j],6),round(score[i,j],2)

def audit():
    out=csv.writer(sys.stdout,lineterminator='\n')
    out.writerow(['key','v','cents','B','fit_of_6'])
    for r in rows('audit.csv'):
        k=int(r['key'])
        if k<=34:
            out.writerow([k,r['v'],*modal(k,np.array([float(r['peak'+str(n)]) for n in range(1,7)]))])


def reliable():
    invalid={(int(r['key']),int(r['v'])) for r in rows('audit.csv')
             if int(r['other_key'])!=int(r['key']) and float(r['min_corr'])>.999}
    invalid.update((int(r['key']),int(r['v'])) for r in rows('modal.csv')
                   if abs(int(r['cents']))>=50 or float(r['fit_of_6'])<4)
    return {p:r for p,r in by_note('ref.csv').items() if p not in invalid}

def proxies(measured):
    # Predict spectral ratios only. No imputed value enters the donors.
    y={p:float(r['upper']) for p,r in measured.items()}
    def predict(k,v,lo,hi):
        if v==76 and (k,38) in y and (k,115) in y:
            return 'same_key',y[k,38]+(76-38)/(115-38)*(y[k,115]-y[k,38])
        donors=sorted([j for j in range(lo,hi+1) if j!=k and (j,v) in y],key=lambda j:(abs(j-k),j))[:3]
        return 'neighbor_median',np.median([y[j,v] for j in donors])
    out=csv.writer(sys.stdout,lineterminator='\n')
    out.writerow('key v kind method upper_dB observed_dB abs_error'.split())
    for lo,hi in [(21,31),(95,108)]:
        for k in range(lo,hi+1):
            for v in [38,76,115]:
                method,p=predict(k,v,lo,hi)
                row=[k,v,'withheld' if (k,v) in y else 'estimate',method,round(p,3)]
                out.writerow(row+([y[k,v],round(abs(y[k,v]-p),3)] if (k,v) in y else ['','']))

if __name__=='__main__':
    if '--targets' in sys.argv:
        proxies(reliable())
    else:
        audit()
