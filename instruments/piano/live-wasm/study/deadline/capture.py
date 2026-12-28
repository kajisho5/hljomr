"""Apply the trial room's two condenser mics to identical duet positions."""
import subprocess
import sys
import numpy as np
from listen import NOTES, HEADER, measure, timing

print(HEADER+',attack,body,late,tail,dominant,ring')
keys = [24,36,48,60,66,72,84,90,94,96,100,108]
for source,path in zip(('350','400'),sys.argv[2:]):
    dry=np.fromfile(path,'<f4').reshape(len(NOTES),57600,3)
    data=dry[[NOTES.index((k,115)) for k in keys]]
    raw=subprocess.check_output(['node',sys.argv[1],'duet'],input=data.tobytes())
    stereo=np.frombuffer(raw,'<f4').reshape(len(keys),57600,2)
    for key,y in zip(keys,stereo):
        x=y[:,int(key>=60)].astype(float)
        print(source,key,115,*measure(x,48000,key),*timing(x,48000,key),sep=',')
