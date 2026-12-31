"""EXP-PNO-1808. Run with Python >=3.10, NumPy, SciPy. Dedicated output only."""
from pathlib import Path
from concurrent.futures import ThreadPoolExecutor
import csv, hashlib, io, subprocess, sys, wave
import numpy as np
from scipy.signal import resample_poly

SR=96000
GAIN=48.
MAIN=(68,71)
CONTROL=(55,57,60,62)
CASES=('one','split+pulse','pair+pulse+straight','split+pulse+rest','pair+pulse+rest+straight',
       'pair+pulse+locked+bright+straight','pair+pulse+locked+dark+straight',
       'pair+pulse+locked+dark','pair+straight','pair+straight+rest','three','two','sym',
       'two+elastic','two+constant','two+small','two+reduce','two+moment','two+heavy','two+damped',
       'two+wide','two+straight','two+tension','two+density','two+bend','two+angle','two+light',
       'two+compound','two+light+bend','two+light+angle','two+bend+angle')
if __name__=='__main__':
    EXE=Path(sys.argv[1]).resolve()
    OUT=Path(sys.argv[2]).resolve()
    OUT.mkdir(exist_ok=True,parents=True)
    if any(OUT.iterdir()):
        raise FileExistsError(OUT)
base=Path(__file__).resolve().parent
sha=hashlib.sha256(b''.join(p.read_bytes() for p in
  [base.parent/'src/lib.rs',base/'bridge.rs',base/'driver.rs',base/'measure.py'])).hexdigest()
files=[]

def table(name,cols):
    f=(OUT/(name+'.csv')).open('x',encoding='utf8',newline='')
    files.append(f)
    w=csv.writer(f)
    w.writerow(cols.split())
    def put(*row):
        w.writerow([format(x,'.12g') if isinstance(x,(np.floating,float)) else x for x in row])
    return put

if __name__=='__main__':
    audit=table('model_run','run_id key case rate_Hz seconds excitation input_sha256 code_sha256 input_J defect_rel growth_rel exchange_rel passive_peak_rel contact_peak_N contact_s last_step transition_checks felt_J board_heat_J vertical_J lateral_J roll_J poles peak_digital')
    banks=table('banks','run_id sec string polarization energy_J heat_J direct_J to_board_J')
    decay=table('decay','run_id sec h dB snr valid rel_dB normal_rel_dB normal_valid energy_J main_J common_J differential_J coherence')
    metrics=table('metrics','run_id h n_valid initial_dB_s late_dB_s two_stage one_dB three_dB recovery_dB recovery_end_s delta_J coherent_before coherent_after')
    compare=table('compare','case key rate_Hz window reference_count common lost median_dB p90_dB max_dB h_worst t_worst_s')
    impulse=table('impulse','case input_axis work_J heat_J defect_rel max_recip_rel min_eigen_rel')
    waveform=table('waveform','case key total_diff_dB attack_diff_dB after_diff_dB board_work_delta_J')
    mobility=table('mobility','case Hz output input real_m_s_N imag_m_s_N')

def wav(name,x):
    y=resample_poly(x,1,2,axis=0,window=('kaiser',10.0))
    assert abs(y).max()<.999 and np.all(np.std(y,axis=0)>0)
    q=np.rint(y*2**23).astype('<i4',order='C').view('u1').reshape(-1,4)[:,:3]
    path=OUT/name
    with wave.open(str(path),'wb') as f:
        f.setparams((2,3,48000,0,'NONE','NONE'))
        f.writeframes(q.tobytes())
    with wave.open(str(path),'rb') as f:
        assert f.getnframes()==len(y) and f.readframes(len(y))==q.tobytes()

def render(params):
    k,c,sr=params
    duration=5.2 if k in MAIN and c in ('two','sym','two+compound') and sr==SR else 3.2
    n=round(duration*sr)
    args=[str(k),str(sr),str(n),c]
    p=subprocess.run([EXE,*args],capture_output=True)
    if p.returncode:raise RuntimeError((args,p.stderr[-500:]))
    x=np.frombuffer(p.stdout,dtype='<f4').reshape(n,3).astype(float)*GAIN
    assert np.all(np.isfinite(x))
    data=p.stderr.decode().strip().splitlines()
    meta=np.fromstring(data[-1][2:],sep=',')
    def rows(tag):
        return np.loadtxt(io.StringIO('\n'.join(v[2:] for v in data if v.startswith(tag+','))),delimiter=',')
    B=rows('B')
    H=rows('H').reshape(-1,6,8)
    assert np.allclose(H[:,0,0]/sr, np.arange(1,len(H)+1)/10)
    assert max(meta[1:4])<1.e-8
    if c.startswith('split+pulse+rest'):assert meta[4]==0
    if c in ('pair+pulse+rest+straight','sym','pair+straight+rest'):assert meta[4]>1.e-6
    if 'pulse' not in c:assert meta[8]==sr//200 and meta[5]>0
    if c=='two+elastic':assert abs(meta[9])+abs(meta[10])<1.e-10*meta[0]
    if c=='pair+pulse+locked+dark+straight':assert np.max(abs(x))<1.e-10
    if duration>5:wav(f'{k}-{c}.wav',x[:,:2])
    length=sr//5
    hann=np.hanning(length)[:,None]
    f=440*2**((k-69)/12)
    hz=np.arange(length//2+1)*5
    d=abs(hz[None,:]-f*np.arange(1,7)[:,None])
    masks=[(a<min(0.4*f,11+0.075*f),(a>65)&(a<145)) for a in d]
    db=lambda a:10*np.log10(np.maximum(a,1.e-30))
    spectra=[]
    for j in range(len(H)-1):
        start=round(j*sr/10)
        F=abs(np.fft.rfft(hann*x[start:start+length],axis=0)/(length/2))**2
        P=np.stack((F[:,:2].sum(axis=1),F[:,2]),axis=1)
        columns=[]
        for m,bg in masks:
            level=db(P[m].sum(axis=0))
            snr=level-db(np.median(P[bg],axis=0)*m.sum())
            columns.append([level,snr,(level>-110)&(snr>18)])
        spectra.append(columns)
    keep=sr==SR and c in ('two','two+small','two+reduce','two+moment','two+constant')
    audio=x[:3*SR,:2].copy() if keep else None
    return params,duration,hashlib.sha256(' '.join(args).encode()).hexdigest(),meta,np.max(abs(x[:,:2])),B,H[:-1],np.array(spectra),audio

def save(k,c,sr,duration,sig,meta,peak,B,H,P):
    name=f'{k}-{c}-{sr}'
    audit(name,k,c,sr,duration,'modal_v' if 'pulse' in c else 'v76',sig,sha,*meta,peak)
    for step,*row in B:banks(name,step/sr,*row)
    valid=(P[:,:,2,:]>0)&(P[0,:,2,:]>0)
    rel=P[:,:,0,:]-P[0,:,0,:]
    times=H[:,0,0]/sr
    coherence=np.hypot(H[:,:,5],H[:,:,6])/np.maximum(1.e-50,H[:,:,7])
    for a,t in enumerate(times):
        for i in range(6):
            e,m,u=H[a,i,2:5]
            decay(name,t,i+1,*P[a,i,:2,0],int(valid[a,i,0]),*rel[a,i],int(valid[a,i,1]),e,m,u,m-u,coherence[a,i])
    for i in range(6):
        ok=valid[:,i,0]&(times<=3)
        y=rel[:,i,0]
        e=H[:,i,2]
        def slope(a,b):
            good=ok&(times>=a)&(times<=b)
            if good.sum()<4:return np.nan
            return np.polyfit(times[good],y[good],1)[0]
        s=slope(0.1,0.7)
        t=slope(1.5,3.)
        def val(z):
            return z if np.isfinite(z) else 'NA'
        two=int(s<0 and t<=0 and t-s>=3) if np.isfinite(t+s) else 'NA'
        idx=np.flatnonzero(ok[:-1]&ok[1:]&(np.diff(e)<0)&(np.diff(y)>=3))
        best=['NA']*5
        if len(idx):
            j=idx[np.argmax(np.diff(y)[idx])]
            best=[y[j+1]-y[j],times[j+1],e[j+1]-e[j],*coherence[j:j+2,i]]
        metrics(name,i+1,ok.sum(),val(s),val(t),two,y[9] if ok[9] else 'NA',y[29] if ok[29] else 'NA',*best)
    return rel[:30],valid[:30]

def difference(label,k,sr,r,q,axis=0):
    delta=abs(r[0][:,:,axis]-q[0][:,:,axis])
    ref=r[1][:,:,axis]
    common=ref&q[1][:,:,axis]
    for tag,mask in [('all',np.ones_like(ref)),('one_three',np.isin(np.arange(30),[9,29])[:,None])]:
        v=common&mask
        w=ref&mask
        stats=['NA']*5
        if v.any():
            a,b=np.unravel_index(np.argmax(np.where(v,delta,-1.)),v.shape)
            stats=[*np.percentile(delta[v],[50,90,100]),b+1,(a+1)/10]
        compare(label,k,sr,tag,w.sum(),v.sum(),w.sum()-v.sum(),*stats)

def probe(c):
    p=subprocess.run([EXE,'68',str(SR),str(SR),c,'impulse'],capture_output=True,check=True)
    x=np.frombuffer(p.stdout,dtype='<f8').reshape(3,SR,3)
    y=np.fft.rfft(x,axis=1).transpose(1,2,0)[20:16001]
    norm=np.max(abs(y),axis=(1,2))
    rev=np.max(abs(y-y.transpose(0,2,1)),axis=(1,2))/norm
    eig=np.linalg.eigvalsh((y+y.conj().transpose(0,2,1))*0.5)[:,0]/norm
    assert rev.max()<=1.e-10 and eig.min()>=-1.e-10
    for line in p.stderr.decode().splitlines():
        impulse(c,*np.fromstring(line,sep=','),rev.max(),eig.min())
    # Work-conjugate point coordinates at -5/0/+5 mm, lateral and roll.
    T=np.array([[1.,0.,-1.],[1.,0.,0.],[1.,0.,1.],[0.,1.,-1.],[0.,0.,1.]])
    for f in sorted(set(range(50,6401,50))|{round(440*2**((k-69)/12)*h) for k in MAIN for h in range(1,7)}):
        M=T@y[f-20]@T.T
        for i,j in np.ndindex(M.shape):
            mobility(c,f,i,j,M[i,j].real,M[i,j].imag)

if __name__=='__main__':
    results={}
    tasks=[(k,c,SR) for k in MAIN for c in CASES]
    tasks+=[(k,'two',s) for k in MAIN for s in (44100,48000,88200,176400,192000,384000)]
    tasks+=[(k,c,SR) for k in CONTROL for c in ('two','two+compound','two+reduce','two+moment','sym')]
    refs={}
    with ThreadPoolExecutor(max_workers=3) as pool:
        for params,*args in pool.map(render,tasks):
            audio=args.pop()
            results[params]=save(*params,*args)
            if audio is not None:
                k,c,sr=params
                B=args[4]
                work=B[B[:,0]==3*SR,-1].sum()
                if c=='two':refs[k]=audio,work
                else:
                    ref,w=refs[k]
                    def err(a,b):
                        return 10*np.log10(np.sum((ref[a:b]-audio[a:b])**2)/np.sum(ref[a:b]**2))
                    waveform(c,k,err(0,len(ref)),err(0,3360),err(3360,len(ref)),work-w)
            print(*params,flush=True)
    for (k,c,sr),q in results.items():
        if sr!=SR or (k in MAIN and c=='two'):
            if sr!=384000:difference('rate',k,sr,results[k,'two',384000],q)
        elif c!='two' and not 'pulse' in c:
            difference(c,k,sr,results[k,'two',SR],q)
            if c in ('two+constant','two+reduce','two+small','two+moment'):
                difference(c+'_normal',k,sr,results[k,'two',SR],q,1)
    for c in ('two','two+straight','two+constant','two+small','two+reduce','two+moment','two+heavy','two+damped'):probe(c)
    for f in files:f.close()
