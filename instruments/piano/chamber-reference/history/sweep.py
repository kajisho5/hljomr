"""EXP-PNO-1795. Usage: python sweep.py path/to/port NEW_OUTPUT_DIR"""
import csv
import io
from pathlib import Path
import subprocess as sp
import sys
import wave
from concurrent.futures import ThreadPoolExecutor

import numpy as np

EXE = Path(sys.argv[1]).resolve()
OUT = Path(sys.argv[2]).resolve()
OUT.mkdir(parents=True, exist_ok=True)
A = "rigid+slope+tilt"
KEYS = [33,36,48,55,57,60,62,65,68,69,70,71,72,73,76,84,96]
MAIN = [68,71]

def db(v):
    return 10*np.log10(np.maximum(v,1e-60))

def table(name, header):
    f = (OUT/(name+'.csv')).open('x', newline='',encoding='utf8')
    w = csv.writer(f)
    w.writerow(header.split())
    def put(*args):
        w.writerow([format(i,'.12g') if isinstance(i,(np.floating,float)) else i for i in args])
    return put

def render(k,v,sr,m,duration=3.2,gap=0):
    cmd = [str(EXE),str(k),str(v),str(sr),str(duration),m,str(gap)]
    test = sp.run(cmd, capture_output=True)
    if test.returncode:
        raise RuntimeError((cmd, test.stderr[-500:]))
    x = np.frombuffer(test.stdout,dtype='<f4').reshape(-1,5)
    assert len(x)==round(duration*sr) and np.isfinite(x).all()
    s,header=test.stderr.rstrip().rsplit(b'\n',1)
    meta=np.fromstring(header.decode(),sep=',')
    z=np.loadtxt(io.BytesIO(s),delimiter=',').reshape(-1,2 if k<49 else 3,6,2,20)
    drift=np.max(abs(z[...,7]+z[...,15]+z[...,16]-z[...,17]))/meta[2]
    err=np.max(abs(z[...,12]+z[...,13]-z[...,18]-z[...,19]))/meta[2]
    assert drift<1e-7 and err<1e-7 and meta[3]<1e-7 and meta[4]<1e-7
    return x, z, [*meta,drift,err]

def write(name,y,rate):
    # Symmetric anti-alias filter, same scale across all files.
    r=rate//48000
    n=np.arange(-32*r,32*r+1)
    fir=(.905/r)*np.sinc(n*.905/r)*np.kaiser(len(n),10.)
    fir/=fir.sum()
    a=np.array([np.convolve(t,fir,'same')[::r] for t in y[:,:2].T]).T*24
    assert abs(a).max()<.999
    q=np.rint(a*2**23).astype('<i4',order='C').view('u1').reshape(-1,4)[:,:3]
    with wave.open(str(OUT/name),'wb') as out:
        out.setparams((2,3,48000,0,'NONE','NONE'))
        out.writeframes(q.tobytes())

def take(spec):
    k,v,sr,model=spec
    length=8.3 if k in MAIN and v==76 and sr==96000 and model in ('full','rigid','slope',A) else 3.2
    x,z,meta=render(*spec,duration=length)
    if length>8:
        write(f'{k}-{model}.wav',x,sr)
    f0,B=meta[:2]
    width=sr//10
    win=np.hanning(2*width)
    hz=np.fft.rfftfreq(len(win),1/sr)
    H=np.arange(1,7)
    centers=f0*H*np.sqrt((1+B*H**2)/(1+B))
    # Use physically predicted stretched frequencies; save baseline method too.
    bins=[np.flatnonzero(abs(hz-f)<min(20,.36*f0)) for f in centers]
    fixed=[np.flatnonzero(abs(hz-f0*h)<min(.4*f0,11+.075*f0)) for h in H]
    curves=[]
    snapshots=[]
    times=z[:,0,0,0,0]/sr
    for a in range(3,len(z)-3,2):
        t=times[a]
        mid=round(sr*t)
        Y=np.fft.rfft(x[mid-width:mid+width,:2]*win[:,None],axis=0)
        p=np.sum(abs(Y)**2,axis=1)*2/(len(win)*(win@win))
        power=np.array([p[b].sum() for b in bins])
        old=np.array([p[b].sum() for b in fixed])
        zz=z[a]
        force=zz[...,8]+1j*zz[...,9]
        coherence=np.abs(force.sum((0,2)))/np.maximum(abs(force).sum((0,2)),1e-28)
        en=zz[...,7].sum((0,2))
        # Difference energy after removing the string-average component per polarization.
        amp=np.sqrt(zz[...,7])*np.exp(1j*zz[...,6])
        dif=(abs(amp-amp.mean(axis=0))**2).sum((0,2))/np.maximum(en,1e-60)
        if a==3:
            e0,p0,o0=en,power,old
        curves.append(np.stack([np.full(6,t),H,db(power/p0),db(en/e0),db(old/o0),coherence,dif,db(power),en,zz[...,16].sum((0,2))],axis=-1))
        if t in [.1,.5,1.,2.,3.,4.,8.]:
            snapshots.extend(zz.reshape(-1,20).tolist())
    return spec,meta,np.array(curves),snapshots

def seq(spec):
    k,v,sr,m=spec
    y,_,meta=render(*spec,duration=6.5,gap=9.)
    # gap beyond duration yields a single launch with identical hammer travel.
    if k==68 and m==A:
        write('68-alone.wav',y[:3*sr],sr)
    rows=[]
    for seconds in (.15,.249,.25,.251,.42,1.,2.,5.5):
        n=round(seconds*sr)
        z,_,info=render(*spec,duration=seconds+.75,gap=seconds)
        if k==68 and m==A and seconds in (.25,.251):
            write(f'68-gap-{round(1000*seconds)}.wav',z,sr)
        assert np.array_equal(z[:n],y[:n])
        d=z[n:].astype('d')-y[n:len(z)]-y[:len(z)-n]
        def ratio(channel,duration):
            span=round(duration*sr)
            a=np.mean(d[:span,channel]**2)
            b=np.mean(y[:span,channel].astype('d')**2)
            return db(a/b)
        rows.append([*spec,seconds,ratio(2,.01),ratio(slice(0,2),.08),ratio(slice(0,2),.75),y[:,2].max(),z[n:,2].max(),info[3],info[4],info[14],info[15]])
    return rows

def main():
    keys="key v sr model "
    audit=table('audit',keys+"Hz B drive_J residual growth heat_felt_J heat_string_J heat_board_J contact_s force_N baseline_delta vertical_J transverse_J board_J local_drift board_drift")
    curves=table('curves',keys+"t H dB_stretched dB_energy dB_fixed coherence dissimilarity power_dB energy_J work_J")
    snap=table('state',keys+"sample string H polar q_m v_ms phase_rad E_J real_N imag_N common_m differential_m board_J board_heat_J port heat_J to_board_J strike_J common_J differential_J")
    strike=table('strike',keys+"gap force_residual_dB attack_residual_dB residual_dB first_peak_N second_peak_N residual growth local_drift board_drift")
    batch=[(k,76,96000,m) for k in MAIN for m in ('full','slope','steep','loss','tilt','reverse','flat','rigid','tight','loose','locked','locked+slope','slope+tilt','slope+rigid','rigid+tilt',A,A+'+loss',A+'+elastic')]
    batch.extend((k,76,sr,A) for k in MAIN for sr in [48000,192000,384000])
    batch.extend((k,v,96000,m) for k in (60,62,68,71) for v in [38,115] for m in ['full',A])
    batch.extend((k,76,96000,m) for k in KEYS if k not in MAIN for m in ['full',A,'rigid'])
    with ThreadPoolExecutor(2) as pool:
        for args,meta,c,z in pool.map(take,batch):
            audit(*args,*meta)
            for row in c.reshape(-1,c.shape[-1]):
                curves(*args,*row)
            if args[0] in MAIN and args[2]==96000 and args[1]==76:
                for row in z:
                    snap(*args,*row)
            print(*args,meta[3],flush=True)
        for rows in pool.map(seq,[(k,76,96000,m) for k in MAIN for m in ('full',A)]):
            for row in rows:
                strike(*row)
            print(*rows[0][:4],'repeat',flush=True)

if __name__=='__main__':
    main()
