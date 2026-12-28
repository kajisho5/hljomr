"""Compare the full ff compass at matched nominal microphone locations."""
import csv
import sys
from pathlib import Path

import numpy as np
from field import capture, NOTES

base = Path(__file__).resolve().parent
sys.path.insert(0, str(base.parent / "deadline"))
from listen import local, measure, timing


def read(m):
    return np.fromfile(m, "<f4").reshape(88, 57600, 3)


def values(x, rate, k):
    s = measure(x, rate, k)
    return [s[0], s[1], s[3], *timing(x, rate, k)[:4]]


def name(k):
    return "C C♯ D D♯ E F F♯ G G♯ A A♯ B".split()[k%12]+str(k//12-1)


def scan(lib, dry, stereo):
    assert stereo.shape == (88,57600,2) and np.isfinite(stereo).all()
    out = csv.writer(sys.stdout, lineterminator="\n")
    metrics = ["start_ms","peak_hz","upper","attack","body","late","tail"]
    out.writerow(["key","midi","note","channel","new_ff",
                  *[f"{src}_{metric}" for src in ("Iowa","sum","mic") for metric in metrics],
                  *["diff_"+m for m in metrics[2:]],"opposite_upper_diff","opposite_attack_diff"])
    for i, (a,b) in enumerate(zip(dry,stereo,strict=True)):
        k = i+21
        left = int(k < 60)
        x = local(lib,k,115)
        ref = values(x[:,1-left],44100,k)
        mix = values(a.sum(-1).astype(float),48000,k)
        mic = values(b[:,1-left].astype(float),48000,k)
        alt = values(x[:,left],44100,k)
        alt_mic = values(b[:,left].astype(float),48000,k)
        diff = np.round(np.subtract(mic,ref)[2:],3)
        other = np.round(np.subtract(alt_mic,alt)[2:4],3)
        assert np.isfinite(diff).all() and np.isfinite(other).all()
        out.writerow([i+1,k,name(k),"L" if left else "R",int((k,115) not in NOTES),
                      *ref,*mix,*mic,*diff,*other])


if __name__ == "__main__":
    lib, raw, capsule = sys.argv[1:]
    dry = read(raw)
    stereo = capture(capsule,dry,"close")
    scan(Path(lib),dry,stereo)
