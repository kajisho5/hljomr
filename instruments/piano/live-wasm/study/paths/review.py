"""EXP901–904. Read local isolated recordings for analysis only."""
from decompose import root, reliable, np, csv, sys, Path
from measure import inspect, LAYERS, NAMES, subprocess
from infer import modal
from tone import levels
from scipy.signal import find_peaks

def write(file,header,rows):
    with (root/(file+'.csv')).open('w') as f:
        w=csv.writer(f,lineterminator='\n')
        w.writerow(header.split())
        w.writerows(rows)

def original(k,v):
    src=folder/f'Piano.{LAYERS[v]}.{NAMES[k%12]}{k//12-1}.aiff'
    b=subprocess.check_output(['ffmpeg','-v','error','-threads','1','-i',src,'-t','7','-ac','2','-ar','44100','-f','f32le','-'])
    return np.frombuffer(b,'<f4').reshape(-1,2)[:,int(k>=60)].astype(float)

def fit(x,r,key):
    assert len(x)==r
    y=abs(np.fft.rfft(x*np.hanning(r),r*4))
    ix=find_peaks(y[:80000],distance=64)[0]
    peaks=ix[np.argsort(-y[ix])[:6]]/4
    return modal(key,peaks)

def study():
    bass=[]
    floor=[]
    for (k,v),row in sorted(valid.items()):
        if k>36 and k not in [60,69,91,92] and not (k>=95 and v==38): continue
        x=original(k,v)
        i=round(44.1*float(row['start']))
        if k<=36:
            a=fit(x[i:i+44100],44100,k)
            b=fit(x[i+22050:i+66150],44100,k)
            comparable=min(a[2],b[2])>=4 and max(abs(a[0]),abs(b[0]))<50
            bass.append([k,v,*a,*b,int(comparable),row['body'],row['late'],row['tail']])
        else:
            # Same 80 ms Hann before and after. Guard the last 20 ms before attack.
            def band(y):
                f=440*2**((k-69)/12)
                p=abs(np.fft.rfft(y*np.hanning(len(y)),44100))**2
                return np.array([p[:70].sum(),p[round(.96*f):round(1.06*f)].sum(),p.sum()])
            n=3528
            before=[band(x[j-n:j]) for j in range(i-882,n-1,-n)][:4]
            tail=(band(x[i+38808:i+42336])+band(x[i+42336:i+45864]))/2
            contrast=['']*3
            if before:
                bg=np.median(before,axis=0)
                contrast=[round(10*np.log10(t/g),3) if g>0 else '' for t,g in zip(tail,bg)]
            floor.append([k,v,len(before),*contrast,*levels(x,44100,k,float(row['start']))[:3]])
    write('bass','key v cents0 B0 fit0 cents500 B500 fit500 usable body late tail',bass)
    write('noise','key v windows below70_dB fundamental_dB total_dB f200 f440 f880',floor)

def capture(data,preset):
    out=subprocess.check_output(['node',host,'duet',preset],input=data.tobytes())
    return np.frombuffer(out,'<f4').reshape(len(data),57600,2)
def coil(path):
    data=np.memmap(path,dtype='<f4',mode='r',shape=(144,57600,3))
    rows=[]
    for j in range(0,144,18):
        for i,x in enumerate(capture(data[j:j+18],'close'),j):
            k,v=21+i//9,[38,76,115][i//3%3]
            row=inspect(x[:,0].astype(float),48000,k)
            rows.append([k,v,int((k,v) in valid),[1,0,.5][i%3],*row[:5]])
    write('winding','key v use gain upper attack body late tail',rows)

def sweep(wasm):
    rows=[]
    keys=[(k,v) for k in [60,69,91,92] for v in [38,76,115]]
    for mask in [0,4,8,32,63]:
        raw=subprocess.check_output(['node',root/'render.cjs',wasm,'63','--801','--paths',str(mask),*[f'{k}/{v}' for k,v in keys]])
        data=np.frombuffer(raw,'<f4').reshape(len(keys),57600,3)
        for pos in ['close','raised','under']:
            for (k,v),x in zip(keys,capture(data,pos)):
                y=x[:,1].astype(float)
                row=inspect(y,48000,k)
                rows.append([k,v,mask,pos,*row[:5],*levels(y,48000,k,row[9])[:3]])
    write('focus','key v mask mic upper attack body late tail f200 f440 f880',rows)

if __name__=='__main__':
    valid=reliable()
    if sys.argv[1]=='refs':
        folder=Path(sys.argv[2])
        study()
    else:
        host=sys.argv[2]
        if sys.argv[1]=='coil': coil(sys.argv[3])
        else: sweep(sys.argv[3])
