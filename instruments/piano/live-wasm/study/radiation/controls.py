"""Eight independent observation/decay controls on isolated, synthesized notes."""
import sys
import numpy as np
from spectra import measure, render

print('mask,key,v,diff_db,upper_250,upper_control,decay_250,decay_control')
for bit,key in zip(range(8),[100,96,96,100,36,60,54,30]):
    notes = [(key,v) for v in (38,115)]
    a = render(sys.argv[1],0,notes)
    b = render(sys.argv[1],1<<bit,notes)
    for (k,v),x,y in zip(notes,a,b):
        d = 20*np.log10(np.linalg.norm(x-y)/np.linalg.norm(x))
        assert np.isfinite(d)
        m,n = [measure(t.sum(-1).astype(float),48000,k) for t in (x,y)]
        print(1<<bit,k,v,round(float(d),3),m[3],n[3],m[8],n[8],sep=',')
