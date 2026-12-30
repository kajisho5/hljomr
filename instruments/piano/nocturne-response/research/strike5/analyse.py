"""Summarize the 1803 probe. Run with the exchange.py output directory."""
import csv
from pathlib import Path
import sys

import numpy as np

d = Path(sys.argv[1])
t = .15
notes = []
for v in (76, 38, 115):
    for k in [68,71,60,62,57,55,48,65,69,70,72,73,76,84,96,33,36]:
        length = 9 if v == 76 and k in (68,71) else 3.5 if v == 76 else .45
        notes.append((k, v, round(t * 48000)))
        t += length + (.85 if v == 76 else .5)
hz = np.arange(4801) * 5
win = np.hanning(9600)[:,None]
with (d/'model.csv').open('w', newline='') as f:
    w = csv.writer(f)
    w.writerow('case key velocity time h level_dB change_dB contrast_dB mono_dB'.split())
    for case in range(5):
        x = np.load(d/f'x{case}.npy', mmap_mode='r')
        for key,v,t in notes:
            f0 = 440 * 2**((key-69)/12)
            half = min(.4*f0, 11+.075*f0)
            first = {}
            for u in ([1,5,10,15,20,25,30] if v == 76 else [1,3]):
                j = t+(u-1)*4800
                y = x[j:j+9600].astype(float)
                mono = 10*np.log10((np.mean(y.mean(1)**2)+1e-30)/(np.mean(y*y)+1e-30))
                p = (abs(np.fft.rfft(y*win, axis=0)/4800)**2).sum(1)
                for h in range(1,7):
                    delta = abs(hz-h*f0)
                    band = delta < half
                    power = p[band].sum()
                    floor = np.median(p[(delta>1.5*half)&(delta<2.5*half)])*band.sum()
                    level = 10*np.log10(power+1e-30)
                    contrast = 10*np.log10((power+1e-30)/(floor+1e-30))
                    if u==1:
                        first[h] = level
                    w.writerow([case,key,v,u/10,h,level,level-first[h],contrast,mono])
