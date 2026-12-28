"""Compare isolated notes at their original sample rates. No signal is exported."""
import csv
from pathlib import Path
import sys
import numpy as np

folder = Path(__file__).parent
sys.path.insert(0, str(folder.parent/'radiation'))
from spectra import local, NOTES, measure, HEADER, start_index, db, spectrum


def timing(x, rate, key):
    f = 440*2**((key-69)/12)
    start = start_index(x, rate, f)
    def rms(a, b):
        z = x[start+round(a*rate):start+round(b*rate)]
        return np.sqrt(np.mean(z*z))
    ref = rms(.02,.18)
    env = [db(rms(a,b)/ref) for a,b in [(0,.02),(.2,.36),(.44,.60),(.88,1.04)]]
    spec = spectrum(x,rate,start)
    # Track partials in units of the detected fundamental. At the bottom
    # of the keyboard use the pitch of the 2nd-6th peak instead.
    f0 = max(range(round(f*.97), round(f*1.06)+1),key=lambda i:spec[i])
    if f < 105:
        peaks = []
        for j in range(2,7):
            k = max(range(round(j*f*.97),round(j*f*1.06)+1), key=lambda i:spec[i])
            peaks.append(k/j)
        f0 = np.median(peaks)
    def energy(a):
        return [np.linalg.norm(a[round(f0*j-max(9,.02*f0*j)):round(f0*j+max(9,.03*f0*j))]) for j in (1,2,3,4,5,6)]
    initial=energy(spec)
    late=energy(spectrum(x,rate,start,.88))
    # The strongest of partials 1..6 is less sensitive to a missing fundamental.
    n=int(np.argmax(initial))
    return [*np.round(env,3),n+1,round(db(late[n]/initial[n]),3)]


def rows(label,source):
    a=None if label=='Iowa' else np.fromfile(source,'<f4').reshape(len(NOTES),57600,3)
    for i,(key,v) in enumerate(NOTES):
        rate = 44100 if a is None else 48000
        x = local(source,key,v)[:,int(key>=60)] if a is None else a[i].sum(-1).astype(float)
        yield [label,key,v,*measure(x,rate,key),*timing(x,rate,key)]


if __name__=='__main__':
    out=csv.writer(sys.stdout,lineterminator='\n')
    out.writerow((HEADER+',attack,body,late,tail,dominant,ring').split(','))
    for arg in sys.argv[1:]:
        name,path=arg.split('=',1)
        out.writerows(rows(name,Path(path)))
