"""Offline analysis of the 3-second, 88-key, three-velocity scale protocol.

Run `measure NAME PATH --shift 576` for an uncompensated Nocturne take,
or --shift 0 for Pianoteq and time-aligned audio. The first model passed to
`compare` is a descriptive reference, not an acoustic ground truth.
"""
import argparse
import csv
import math
from functools import lru_cache
from pathlib import Path
import re
import struct

OUT = Path(__file__).resolve().parent
import numpy as np

FS = 48000
STEP = 3 * FS
N = 264
VEL = (38, 76, 115)
ANCHORS = {48, 57, 60, 65, 67, 68}
NAMES = "C C# D D# E F F# G G# A A# B".split()
RANGES = {
    "A0-C8": tuple(range(21, 109)),
    "A0-G#4": tuple(range(21, 69)),
    "A0-B2": tuple(range(21, 48)),
    "C3-G#4": tuple(range(48, 69)),
    "C3-G#4_other15": tuple(k for k in range(48, 69) if k not in ANCHORS),
    "A4-B5": tuple(range(69, 84)),
    "C6-C8": tuple(range(84, 109)),
}
INVALID = float("nan")


def num(x):
    if isinstance(x, (float, np.floating)):
        return round(float(x), 5) if math.isfinite(x) else ""
    return x


def write_table(path, rows):
    with path.open("w", encoding="utf-8-sig", newline="") as f:
        w = csv.DictWriter(f, fieldnames=list(rows[0]))
        w.writeheader()
        for row in rows:
            w.writerow({k: num(v) for k, v in row.items()})


def read_audio(path):
    if path.suffix.lower() == ".npy":
        a = np.load(path, mmap_mode="r", allow_pickle=False)
    elif path.suffix.lower() == ".wav":
        with path.open("rb") as f:
            riff, size, wave = struct.unpack("<4sI4s", f.read(12))
            if riff != b"RIFF" or wave != b"WAVE":
                raise ValueError("Expected RIFF/WAVE")
            fmt = None
            while True:
                tag, n = struct.unpack("<4sI", f.read(8))
                pos = f.tell()
                if tag == b"fmt ":
                    fmt = struct.unpack("<HHIIHH", f.read(16))
                elif tag == b"data":
                    if fmt != (3, 2, FS, 8 * FS, 8, 32) or n % 8:
                        raise ValueError("Expected 48k stereo IEEE float WAV")
                    a = np.memmap(path, dtype="<f4", mode="r", offset=pos, shape=(n // 8, 2))
                    break
                f.seek(pos + n + n % 2)
    else:
        raise ValueError("Supply a .npy or float32 .wav file")
    if a.ndim != 2 or a.shape[1] != 2 or a.dtype.kind != "f" or a.itemsize not in (4, 8):
        raise ValueError("Need stereo float32/64 frames × 2")
    if not N * STEP <= len(a) < (N + 1) * STEP:
        raise ValueError(f"Expected 792s plus optional tail <3s, got {len(a) / FS}s")
    return a


def db(power):
    return 10.0 * math.log10(max(1e-24, float(power)))


def level(x):
    return db(np.mean(x * x, dtype=np.float64))


@lru_cache(None)
def hann(n):
    return np.hanning(n)[:, None]


@lru_cache(None)
def freq(size):
    return np.fft.rfftfreq(size, 1 / FS)


def spectrum(y, size):
    z = np.fft.rfft(y * hann(len(y)), n=size, axis=0)
    p = (z.real ** 2 + z.imag ** 2).sum(axis=1)
    return z, p, freq(size)


def hf(y):
    _, p, f = spectrum(y, 2048 if len(y) <= 1536 else 8192)
    return db(p[f >= 1900].sum()) - db(p.sum())


def near_peak(p, df, target):
    l = max(1, math.ceil(.945 * target / df))
    h = min(len(p)-2, math.floor(1.055 * target / df))
    j = l + int(np.argmax(p[l:h+1]))
    lo, mid, hi = np.log(np.maximum(p[j-1:j+2], 1e-24))
    if j == l or j == h or mid < max(lo, hi) or mid <= min(lo, hi):
        return INVALID, db(p[j])
    correction = .5 * (lo - hi) / (lo - 2 * mid + hi)
    return (j + correction) * df, db(p[j])


def partials(x, k, target, z, p, f):
    # 35ms after the latency reference. Long enough for the bass,
    # short enough to avoid averaging away brief treble notes.
    t, nfft = (1100, 65536) if k < 43 else (560, 32768) if k <= 84 else (245, 16384)
    spec = spectrum(x[35*48:t*48], nfft)[1]
    estimates = [near_peak(spec, FS / nfft, j * target) for j in (1, 2, 3)]
    (f1, l1), (f2, l2), (f3, l3) = estimates
    valid = (math.isfinite(f1) and abs(1200 * math.log2(f1/target)) < 70
             and l1 >= max(l2, l3) - 38
             and (k > 84 or abs(f2/f1-2) < .06 or abs(f3/f1-3) < .12))
    hz = f1 if valid else INVALID
    ratios = [INVALID] * 4
    phase, mono, h2bend = INVALID, INVALID, INVALID
    if valid and 36 <= k <= 84:
        # Integrate full lobes instead of comparing individual FFT bins.
        # Adjacent partials are separated by >=65 Hz and all masks are disjoint.
        bands = []
        for i, (fr, _) in enumerate(estimates, 1):
            center = fr if math.isfinite(fr) and abs(fr / (i * f1) - 1) < .028 else i * f1
            half_width = min(f1 * .30, max(15, .008 * center))
            bands.append(abs(f - center) <= half_width)
        band_level = [db(p[b].sum()) for b in bands]
        ratios[0:2] = [v - band_level[0] for v in band_level[1:]]
        left, right = z[bands[0]].T
        # R minus L in degrees; integrating complex cross power handles the wrap.
        if band_level[0] > db(p.sum()) - 45:
            phase = np.angle(np.vdot(left, right), deg=True)
            mono = db(np.sum(abs(left + right)**2) / 2) - band_level[0]
        late = spectrum(x[920*48:1080*48], 8192)[1]
        l = [db(late[b].sum()) for b in bands]
        for j in (1, 2):
            if min(l[0], l[j]) >= db(late.sum()) - 50 and min(l[0], l[j]) >= db(p.sum()) - 80:
                ratios[j+1] = (l[j] - l[0]) - ratios[j-1]
        if math.isfinite(f2) and abs(f2/f1-2) < .04 and l2 > l1 - 35:
            h2bend = 1200 * math.log2(f2 / (2 * f1))
    return dict(H1_Hz=hz, cents=1200 * math.log2(hz / target) if valid else INVALID,
                H2_offset_cents=h2bend, H2_H1_band_dB=ratios[0], H3_H1_band_dB=ratios[1],
                H2_H1_change_1s_dB=ratios[2], H3_H1_change_1s_dB=ratios[3],
                H1_phase_R_minus_L_deg=phase, H1_mono_loss_dB=mono)


def measure_note(a, idx, shift, model):
    k = 21 + idx % 88
    target = 440 * 2 ** ((k-69)/12)
    t = STEP * idx + shift
    x = a[t:t + 48*2900].astype("d", copy=False)
    if len(x) != 48*2900 or not np.isfinite(x).all():
        raise ValueError(f"Bad samples at event {idx}")
    def w(i, j):
        return x[48*i:48*j]
    def lv(i, j):
        return level(w(i, j))
    e = w(32, 192)
    early, pre, tail = level(e), lv(1360, 1520), lv(1970, 2130)
    late, middle = lv(920, 1080), lv(320, 480)
    z, p, f = spectrum(e, 8192)
    left, right = (e-e.mean(0)).T
    rho = np.dot(left, right) / max(1e-20, math.sqrt(np.dot(left, left)*np.dot(right, right)))
    # Relative onset from consecutive 1 ms bins. Guard against the previous key's tail.
    prev = level(a[t-4800:t].astype("d")) if idx else -240
    block = w(0, 100).reshape(100, 96)
    ok = (block * block).mean(axis=1) > 10**(max(early - 26, prev + 10)/10)
    onset = np.flatnonzero(ok[:-1] & ok[1:])
    lag = int(onset[0]) if len(onset) else None
    peak = float(np.max(abs(x)))
    return dict(model=model, seconds=3*idx, midi=k, note=NAMES[k%12]+str(k//12-1),
                velocity=VEL[idx//88], offset_samples=shift, onset_ms=lag if lag is not None else "",
                peak=peak, attack_dBFS=lv(0, 32), early_dBFS=early,
                delta_from_prior_tail_dB=early-prev if idx else INVALID,
                HF_0_32_dB=hf(w(0, 32)), HF_onset32_dB=hf(w(lag, lag+32)) if lag is not None else INVALID,
                HF_32_192_dB=db(p[f >= 1900].sum()) - db(p.sum()),
                HF_320_480_dB=hf(w(320, 480)), spectral_centroid_Hz=np.sum(f*p)/max(p.sum(),1e-24),
                delta_early_to_400ms_dB=middle-early, delta_400ms_to_1s_dB=late-middle,
                delta_1s_to_1440ms_dB=pre-late, change_1s_dB=late-early, hold_end_dBFS=pre,
                release_100ms_vs_pre_dB=lv(1660,1740)-pre, release_450ms_vs_pre_dB=tail-pre,
                tail_vs_early_dB=tail-early, side_mid_dB=level(e[:,0]-e[:,1])-level(e[:,0]+e[:,1]),
                correlation_LR=rho, mono_loss_dB=level((e[:,0]+e[:,1])*.5)-early,
                **partials(x, k, target, z, p, f))


def safe_name(name):
    if not re.fullmatch(r'[A-Za-z0-9_.-]+', name):
        raise ValueError("Use an alphanumeric name with optional underscores, dots, or dashes")
    return name


def measure(name, path, shift, out=OUT):
    safe_name(name)
    if not 0 <= shift <= 4800:
        raise ValueError("shift must be between 0 and 4800 samples")
    a = read_audio(Path(path))
    rows = [measure_note(a, j, shift, name) for j in range(N)]
    for j, row in enumerate(rows):
        for metric in ("early_dBFS", "HF_32_192_dB", "change_1s_dB"):
            row["adjacent_"+metric] = row[metric]-rows[j-1][metric] if j % 88 else INVALID
    write_table(out / (name+".csv"), rows)
    print(name, len(rows), "max peak", num(max(r["peak"] for r in rows)),
          "H1 undetermined", sum(not math.isfinite(r["H1_Hz"]) for r in rows),
          "invalid onset", sum(r["onset_ms"] == "" for r in rows))
    return rows


def read_table(name, out):
    with (out/(safe_name(name)+".csv")).open(encoding="utf-8-sig", newline="") as f:
        rows = list(csv.DictReader(f))
    if len(rows) != N or any(int(r["midi"])!=21+j%88 or int(r["velocity"])!=VEL[j//88]
                             or r["model"]!=name for j,r in enumerate(rows)):
        raise ValueError("Wrong 88-key protocol or model name")
    tables = {k: np.array([float(r[k] or "nan") for r in rows]).reshape(3,88)
              for k in rows[0] if k not in ("note", "model")}
    return rows, tables


def finite(y, fun=np.median):
    x = y[np.isfinite(y)]
    return float(fun(x)) if x.size else INVALID


def compare(names, out=OUT):
    all_rows, summary, velocity, diffs = [], [], [], []
    for idx,name in enumerate(names):
        rows, a = read_table(name, out)
        all_rows.extend(rows)
        if idx == 0:
            ref = a
        for band, keys in RANGES.items():
            pick = np.array(keys) - 21
            adjacent = pick[np.isin(pick-1, pick)]
            e = a["early_dBFS"][:,pick]
            d = e[2]-e[0]
            dref = ref["early_dBFS"][2,pick]-ref["early_dBFS"][0,pick]
            h = a["HF_32_192_dB"][2,pick]-a["HF_32_192_dB"][1,pick]
            href = ref["HF_32_192_dB"][2,pick]-ref["HF_32_192_dB"][1,pick]
            velocity.append(dict(model=name, band=band, keys=len(keys),
                velocity_inversions=int((np.diff(e,axis=0)<=0).sum()),
                median_strong_minus_soft_dB=finite(d), median_HF_strong_minus_medium_dB=finite(h),
                HF_reversals=int((h < 0).sum()), reference=names[0],
                median_abs_dynamic_error_dB=finite(abs(d-dref)),
                median_abs_HF_response_error_dB=finite(abs(h-href))))
            for ij,v in enumerate(VEL):
                row=dict(model=name,band=band,velocity=v,keys=len(keys))
                delta=dict(model=name,reference=names[0],band=band,velocity=v,keys=len(keys))
                for key in ("onset_ms","early_dBFS","HF_0_32_dB","HF_onset32_dB","HF_32_192_dB",
                            "HF_320_480_dB","H2_H1_band_dB","H3_H1_band_dB","H2_H1_change_1s_dB",
                            "H3_H1_change_1s_dB","delta_early_to_400ms_dB","delta_400ms_to_1s_dB",
                            "delta_1s_to_1440ms_dB","change_1s_dB","release_100ms_vs_pre_dB",
                            "release_450ms_vs_pre_dB","tail_vs_early_dB","side_mid_dB",
                            "correlation_LR","H1_mono_loss_dB","mono_loss_dB"):
                    x = a[key][ij,pick]
                    row[key]=finite(x)
                    if key != "early_dBFS":
                        delta[key]=finite(abs(x-ref[key][ij,pick]))
                row["H2_H1_count"]=int(np.isfinite(a["H2_H1_band_dB"][ij,pick]).sum())
                row["H1_abs_phase_deg"]=finite(abs(a["H1_phase_R_minus_L_deg"][ij,pick]))
                for key in ("early_dBFS","HF_32_192_dB","change_1s_dB"):
                    steps = abs(a["adjacent_"+key][ij,adjacent])
                    row["max_step_"+key]=finite(steps,np.max)
                    row["median_step_"+key]=finite(steps)
                summary.append(row)
                diffs.append(delta)
    write_table(out/"all_88.csv",all_rows)
    write_table(out/"register_medians.csv",summary)
    write_table(out/"velocity.csv",velocity)
    write_table(out/"paired_median_absolute_difference.csv",diffs)
    for r in velocity:
        if r["band"]=="C3-G#4":
            print({k:num(v) for k,v in r.items()})


if __name__ == "__main__":
    parser=argparse.ArgumentParser(description=__doc__)
    menu=parser.add_subparsers(dest="action",required=True)
    m=menu.add_parser("measure")
    m.add_argument("name")
    m.add_argument("path",type=Path)
    m.add_argument("--shift",type=int,required=True)
    c=menu.add_parser("compare")
    c.add_argument("names",nargs="+")
    for q in (m,c):
        q.add_argument("--out",type=Path,default=OUT)
    args=parser.parse_args()
    args.out.mkdir(parents=True,exist_ok=True)
    if args.action=="measure":
        measure(args.name,args.path,args.shift,args.out)
    else:
        compare(args.names,args.out)
