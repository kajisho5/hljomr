"""After radiation.py, make a local demonstration from isolated single keys."""
from pathlib import Path
import sys, wave, subprocess
import numpy as np
src = Path(sys.argv[1]).resolve()
out = Path(sys.argv[2]).resolve()
exe = src/'target/release/examples'/('radiation4.exe' if sys.platform=='win32' else 'radiation4')
signals = []
for m,c in [(0,88),(0,127),(56<<12,127),(0,88),(0,127),(56<<12,127)]:
    held = int(len(signals)<3)
    raw = subprocess.check_output([exe,str(m),str(c),str(held)])
    y = np.frombuffer(raw,dtype='<f4').reshape(-1,2).copy()
    y[-2400:] *= np.linspace(1.,0.,2400)[:,None]
    signals.append(np.pad(y,((0,120000-len(y)),(0,0))))
z = np.concatenate(signals)
assert np.max(np.abs(z))<1.
with wave.open(str(out/'Pedal.wav'),'wb') as f:
    f.setparams((2,3,48000,len(z),'NONE',''))
    f.writeframes(np.rint(z*8388607).astype('<i4').view('u1').reshape(-1,4)[:,:3].tobytes())
print('peak',abs(z).max(),flush=True)
