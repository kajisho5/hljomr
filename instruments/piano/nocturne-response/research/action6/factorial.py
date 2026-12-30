"""1807d. Distinct build where bit 16 selects Duplex. Keep the private order file off the repository."""
import sys,wave,secrets,hashlib
from pathlib import Path
import numpy as np
from run import Meter,ratio

def wav(path,y,rate):
    pcm=np.rint(y*32767).astype('<i2')
    with wave.open(str(path),'wb') as f:
        f.setnchannels(y.shape[1]);f.setsampwidth(2);f.setframerate(rate);f.writeframes(pcm.tobytes())
    with wave.open(str(path),'rb') as f:
        assert f.getnframes()==len(y) and f.readframes(len(y))==pcm.tobytes()

def run(exe,d,private):
    d.mkdir(parents=True);private.mkdir(parents=True)
    m=Meter(exe,d)
    emit=m.table('Factorial','group key cc64 hit velocity mask RMS_change_dB signal_diff_dB peak_N force_pct touches extra_touches gap0_m min_N interaction_dB')
    clips=[]
    for group,k,cc,vel,gap in [('hold',68,0,[76],0),('repeat',68,127,[76]*9,251),('contrast',60,127,[115,38,38,38,115,38,38,38],330)]:
        takes={};stats={}
        for mask in (15,175,31,191):
            m.new(mask,cc)
            audio=[np.zeros((7200,2))]
            for j,v in enumerate(vel):
                h=3500 if group=='hold' else 120
                z,x=m.read(k,v,h*48)
                stats[mask,j]=z
                audio.append(x)
                if j+1==len(vel):
                    m.send('cc 0')
                m.off(k,64)
                n=(gap-h)*48 if j+1<len(vel) else 192000-sum(len(x) for x in audio)
                _,tail=m.read(k,0,n)
                audio.append(tail)
            y=np.concatenate(audio)
            assert len(y)==192000 and abs(y).max()<.95
            takes[mask]=y
        cross=(takes[191]-takes[31])-(takes[175]-takes[15])
        for j,v in enumerate(vel):
            t=7200+j*gap*48+576
            sl=slice(t,t+4800)
            for mask,ref in [(175,15),(191,31),(31,15),(191,175)]:
                w,r=stats[mask,j],stats[ref,j]
                x,y=takes[mask][sl],takes[ref][sl]
                emit([group,k,cc,j+1,v,f'{mask}-{ref}',ratio(x,y),ratio(x-y,y),w['peak_N'],100*(w['peak_N']/r['peak_N']-1),w['touches'],w['touches']-r['touches'],w['gap0_m'],w['min_N'],ratio(cross[sl],takes[15][sl])])
        for a,b in ((15,175),(31,191)):
            if secrets.randbits(1):a,b=b,a
            clips.append((group,a,b,takes[a],takes[b]))
    m.close()
    (d/'Input.txt').write_text('command_sha256 '+m.sig.hexdigest()+'\nexe_sha256 '+hashlib.sha256(exe.read_bytes()).hexdigest()+'\n')
    secrets.SystemRandom().shuffle(clips)
    with (private/'order.txt').open('x') as key:
        for j,(group,a,b,u,v) in enumerate(clips,1):
            key.write(f'{j} {group} {a} {b}\n')
            for label,x in [('A',u),('B',v)]:
                name=f'{j:02d}{label}.wav'
                wav(d/name,x,48000)
                # Local mono listening copy with a fixed 7 kHz low pass before downsampling.
                t=np.arange(-60,61)
                kernel=np.sinc(t*14000/48000)*np.hanning(len(t))
                y=np.convolve(x.mean(axis=1),kernel/kernel.sum(),mode='same')[::3]
                wav(private/name,y[:,None],16000)
if __name__=='__main__':run(*(Path(x) for x in sys.argv[1:]))
