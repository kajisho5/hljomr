"""Analyse local, isolated piano notes. No download or audio export."""
from pathlib import Path
import subprocess
import sys

import numpy as np
from scipy.signal import butter, sosfilt

KEYS = {84:"C6",90:"Gb6",96:"C7",102:"Gb7",108:"C8"}
CHECK = {88:"E6",94:"Bb6",100:"E7",105:"A7"}
LAYERS = {"pp":38,"mf":76,"ff":115}


def metrics(x, rate, key):
    # Use the treble mic, not an average of time-displaced microphones.
    assert np.isfinite(x).all() and np.max(np.abs(x)) > 0
    f = 440 * 2 ** ((key-69)/12)
    n = round(.003*rate)
    band = butter(4, [.93*f, 1.08*f], btype="bandpass", fs=rate, output="sos")
    filtered = sosfilt(band,x[:2*rate])
    energy = np.convolve(filtered**2, np.ones(n), "valid")
    start = np.argmax(energy >= .01*energy.max())
    def spectrum(offset):
        i = start + round(offset*rate)
        frames = x[i:i+round(.16*rate)]
        assert len(frames)==round(.16*rate)
        return np.abs(np.fft.rfft(frames*np.hanning(len(frames)),rate))
    a,b,c=spectrum(.020),spectrum(.440),spectrum(.880)
    lo,hi=int(.97*f), int(1.06*f)
    def fund(y):
        return np.linalg.norm(y[lo:hi])
    def db(v):
        return 20*np.log10(max(v,1e-10))
    peak=lo+np.argmax(a[lo:hi])
    return np.round([1000*start/rate, peak, 1200*np.log2(peak/f),
                     db(np.linalg.norm(a[int(f*1.5):20000])/fund(a)),
                     db(fund(b)/fund(a)),db(fund(c)/fund(a))],3)


def local(path):
    # Read only the first four seconds of the 16-bit 44.1 kHz stereo AIFF.
    data=subprocess.check_output(["ffmpeg","-v","error","-i",str(path),"-t","4",
                                  "-f","f32le","-"])
    return np.frombuffer(data,dtype="<f4").reshape(-1,2)[:,1].astype(float)


def main(wasm, folder):
    print("source,key,layer,onset_ms,peak_hz,cents,upper_db,fund_440_db,fund_880_db")
    for level in LAYERS:
        for k,note in (KEYS | (CHECK if level=="ff" else {})).items():
            samples=local(folder/f"Piano.{level}.{note}.aiff")
            print("Iowa",k,level,*metrics(samples,44100,k),sep=",")
    for name,mask in [(200,0),("before",1048575),(250,2097151)]:
        raw=subprocess.check_output(["node",Path(__file__).with_name("notes.cjs"),wasm,str(mask),"--reference"])
        takes=np.frombuffer(raw,dtype="<f4").reshape(3,9,57600,3).sum(-1)
        for level,rows in zip(LAYERS,takes):
            for k,x in zip(KEYS | (CHECK if level=="ff" else {}),rows):
                print(name,k,level,*metrics(x.astype(float),48000,k),sep=",")


if __name__=="__main__":
    main(sys.argv[1],Path(sys.argv[2]))
