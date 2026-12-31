"""Grand 1839 | offline reference run. No plugin, MIDI or recordings needed.
python study.py RUST_EXE NEW_DIRECTORY [68] [76|Repeat|Scatter|Chord|Open|Lift|Touch]
"""
from pathlib import Path
import subprocess,sys
import numpy as np
from scipy.io import wavfile
from observe import render

MODEL = 'field+dump+matched+width=2.18+support=0.43+sym=0.86+pos=0.122+mass=0.96+seat=60+spread=1.18+lever=0.09+pivot=9+drag=11+recovery=2.5+curve=0.21+felt=135+frame=300+damper=15.5+shear=2.35+close=0.017+touch=0.35+pedal=0.62'
def run(exe,root,key=68,seq='76',rate=48000, model=MODEL):
    root=Path(root)
    root.mkdir(parents=True,exist_ok=False)
    stem=root/'board'
    with (root/'events.txt').open('w') as fp:
        subprocess.run([Path(exe).resolve(),stem.with_suffix('.f32'),str(rate),str(key),str(seq),model+'+trace','0.70'],stdout=fp,check=True)
    # 25 patches are a check on force extraction only.
    if rate==48000:
        coarse=render(stem,pose='pair',grid=5)
        native=np.fromfile(stem.with_suffix('.f32'),'<f4').reshape(-1,2)
        err=np.linalg.norm(coarse-native)/np.linalg.norm(native)
        if not err<1e-5:raise ArithmeticError(err)
    y=render(stem,rate=rate,pose='seat',grid=128)
    y.astype('<f4').tofile(root/'pressure.f32')
    peak=np.max(abs(y))
    if not np.isfinite(peak) or peak<=0: raise ArithmeticError(peak)
    wavfile.write(root/'preview.wav',48000,(26000*y/peak).astype('<i2'))
    return y

if __name__=='__main__':
    run(sys.argv[1],sys.argv[2],int(sys.argv[3]) if len(sys.argv)>3 else 68,
        sys.argv[4] if len(sys.argv)>4 else '76',int(sys.argv[5]) if len(sys.argv)>5 else 48000)
