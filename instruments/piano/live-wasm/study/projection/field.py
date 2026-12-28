"""Render identical microphone coordinates in the separately hosted room."""
import csv
import sys
import subprocess
from pathlib import Path
import numpy as np

folder = Path(__file__).resolve().parent
sys.path.insert(0, str(folder.parent / 'afterglow'))
from measure import HEADER, NOTES, inspect

def capture(host, inputs, preset):
    raw = subprocess.check_output(["node",host,"duet",preset],input=inputs.tobytes())
    stereo = np.frombuffer(raw, "<f4").reshape(len(inputs),57600,2)
    assert np.isfinite(stereo).all() and np.all(np.abs(stereo).max(axis=1)>0)
    return stereo

if __name__ == "__main__":
    out = csv.writer(sys.stdout,lineterminator="\n")
    out.writerow(["preset","channel",*HEADER])
    for arg in sys.argv[3:]:
        name, path = arg.split("=",1)
        dry = np.fromfile(path,"<f4").reshape(len(NOTES),57600,3)
        cases = [(k,v) for k,v in NOTES if k>=48]
        x = dry[[NOTES.index(kv) for kv in cases]]
        for preset in sys.argv[2].split(","):
            stereo = capture(sys.argv[1],x,preset)
            for (key,v),y in zip(cases,stereo):
                for side in (0,1):
                    out.writerow([preset,side,name,key,v,*inspect(y[:,side].astype(float),48000,key)])
