"""EXP-PNO-1776. Python >=3.10, NumPy, compiled Rust probe. Never reads source music."""

import csv
import sys
import wave
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import numpy as np

import quick as q

out = Path(sys.argv[2])
out.mkdir(parents=True, exist_ok=True)


def decimate(x, r):
    if r == 1:
        return x
    k = np.arange(-32 * r, 32 * r + 1)
    f = 0.905 / r
    w = f * np.sinc(f * k) * np.kaiser(len(k), 10.0)
    w /= w.sum()
    return np.column_stack(
        [np.convolve(x[:, ch], w, mode="same")[::r] for ch in range(2)]
    )


def write(name, x):
    assert np.max(abs(x)) < 0.999
    b = np.rint(x * 2**23).astype("<i4").view("u1").reshape(-1, 4)[:, :3].tobytes()
    with wave.open(str(out / name), "wb") as w:
        w.setparams((2, 3, 48000, 0, "NONE", "NONE"))
        w.writeframes(b)


def gsharp():
    a, m = q.render(68, 76, 192000, 4.9, "full")
    a = decimate(a, 4) * 30
    print("Gsharp", a.shape, np.max(abs(a)), np.mean(a * a) ** 0.5, m)
    write("Gsharp4-v76.wav", a)


keys = [33, 36, 48, 55, 57, 60, 65, 68, 69, 70, 71, 72, 73, 76, 84, 96]
header = "key,v,Hz,model,seconds,strings,modes_per_string,f0_Hz,B,E0_J,contact_ms,force_peak_N,rebound_v_ratio,max_balance_ratio,max_felt_gain_ratio,max_energy_increase_ratio,max_horizontal_ratio,hammer_J,vertical_J,horizontal_J,board_J,lost_felt_J,lost_strings_J,lost_board_J,H1_100,H2_100,H3_100,H1_1000,H2_1000,H3_1000,dH1,dH2,dH3,HF_force,HF_string_early,HF_plate_early,HF_string_late,HF_plate_late,rms_early,peak"


def high(a, sr):
    z = np.atleast_2d(a.T)
    p = (abs(np.fft.rfft(z * np.hanning(z.shape[1]))) ** 2).sum(axis=0)
    f = np.fft.rfftfreq(z.shape[1], 1 / sr)
    return 10 * np.log10(
        p[(f > 1900) & (f < 15000)].sum() / (p[f < 15000].sum() + 1e-30) + 1e-30
    )


def trial(spec):
    k, v, sr, name, t = spec
    a, m = q.render(k, v, sr, t, name)
    if len(a) != round(t * sr) or not np.isfinite(a).all():
        raise ValueError(spec)
    h, hf = q.bands(a, sr, m[2], m[3], 0.1)
    l, hfl = q.bands(a, sr, m[2], m[3], 1.0)
    force = a[: round(sr * 0.008), 2].astype(float)
    force = np.pad(force, (len(force), len(force)))
    early = a[: int(sr * 0.2)]
    return [
        *spec,
        *m,
        *h,
        *l,
        *(l - h),
        high(force, sr),
        high(early[:, 3], sr),
        hf,
        high(a[round(0.9 * sr) : round(1.1 * sr), 3], sr),
        hfl,
        np.mean(early[:, :2].astype(float) ** 2) ** 0.5,
        np.max(abs(a[:, :2])),
    ]


def save(name, fields, rows):
    with (out / name).open("w", encoding="utf8", newline="") as file:
        w = csv.writer(file)
        w.writerow(fields.split(","))
        for row in rows:
            w.writerow(
                [
                    format(x, ".11g") if isinstance(x, (float, np.floating)) else x
                    for x in row
                ]
            )
            file.flush()


def measure():
    tests = [(k, v, 96000, "full", 1.2) for k in keys for v in [38, 76, 115]]
    tests += [
        (k, 76, sr, "full", 1.2) for k in keys for sr in [44100, 48000, 192000, 384000]
    ]
    tests += [
        (k, 76, 96000, model, 1.2)
        for model in [
            "initial",
            "dense",
            "locked",
            "vertical",
            "light",
            "slow",
            "softer",
        ]
        for k in keys
    ]
    tests += [(k, 115, 48000, "lossless", 1.2) for k in keys]
    tests += [
        (k, 115, 192000, model, 1.2)
        for k in [33, 60, 68, 71, 84, 96]
        for model in ["full", "softer", "light", "slow"]
    ]
    tests += [(68, 76, 192000, "full", 4.9)]
    with ThreadPoolExecutor(4) as ex:
        save("mechanics.csv", header, ex.map(trial, tests))


if __name__ == "__main__":
    gsharp()
    measure()
