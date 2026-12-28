"""Optional comparison through the separate trial room microphone rack."""
import sys
import subprocess
import numpy as np
from spectra import render, report, HEADER

keys = [24,36,48,60,66,72,84,90,96,100,102,108]
print(HEADER)
for label,mask in [('250',0), ('300',255)]:
    x = render(sys.argv[1],mask,[(k,115) for k in keys])
    data = subprocess.check_output(['node',sys.argv[2]], input=x.tobytes())
    stereo = np.frombuffer(data,'<f4').reshape(len(keys),57600,2)
    for k,y in zip(keys,stereo):
        report(label,y[:,int(k>=60)].astype(float),k,115,48000)
