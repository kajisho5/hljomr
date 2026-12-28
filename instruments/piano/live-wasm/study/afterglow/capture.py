"""Repeat the trial room comparison with a fixed duet and two microphones."""
import csv
import subprocess
import sys

import numpy as np

from measure import HEADER, NOTES, inspect

out = csv.writer(sys.stdout, lineterminator="\n")
out.writerow(HEADER)
cases = [(k, v) for k in [48,54,60,66,72,78,84,90,96,102,108] for v in [115,38]]
cases.extend([(94,115),(100,115)])
for label, path in zip(("400","450"), sys.argv[2:], strict=True):
    raw = np.fromfile(path,"<f4").reshape(len(NOTES),57600,3)
    selected = raw[[NOTES.index(note) for note in cases]]
    data = subprocess.check_output(["node",sys.argv[1],"duet"],input=selected.tobytes())
    stereo = np.frombuffer(data,"<f4").reshape(len(cases),57600,2)
    for (key,v), pair in zip(cases,stereo):
        x = pair[:,int(key>=60)].astype(float)
        assert np.isfinite(pair).all() and np.any(x)
        out.writerow([label,key,v,*inspect(x,48000,key)])
