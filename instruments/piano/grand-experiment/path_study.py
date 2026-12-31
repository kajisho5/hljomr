"""EXP-PNO-1880. Follow the same strike through all stages without normalising the signal."""

import concurrent.futures as cf
import subprocess
import sys
import tempfile
from pathlib import Path

import numpy as np
from impact import db, dump, variant
from observe import kernel
from scipy import signal

fit = (55, 60, 64, 67, 68, 69, 70, 72)
other = (57, 62, 65, 66, 71, 74, 76)
vel = (76, 115, 38)
models = {
    "Full": ("", 0.70),
    "Hard": ("", 1.15),
    "Soft": ("", 0.43),
    "Near": ("+pos=0.097", 0.70),
    "Far": ("+pos=0.147", 0.70),
    "Sharp": ("+width=1.52", 0.70),
    "Wide": ("+width=2.54", 0.70),
    "Felt": ("+felt=0", 0.70),
    "Frame": ("+frame=80", 0.70),
    "NoArm": ("+arm=0", 0.70),
    "LowLoss": ("+curveLoss=0", 0.70),
    "LowCase": ("+case=0", 0.70),
}
models.update(
    Pin=("+local=0.12", 0.7),
    Pin24=("+local=0.24", 0.7),
    Tilt=("+oblique=-0.694738", 0.7),
    Mix=("+local=0.12+oblique=-0.694738", 0.7),
    Turn=("+oblique=-0.32", 0.7),
    Blunt=("+local=0.12+width=2.6", 0.7),
)
models.update(
    Inset=("+pos=0.105", 0.70),
    Outer=("+pos=0.140", 0.70),
    Joint=("+pos=0.105+local=0.12", 0.70),
    Angle=("+pos=0.105+local=0.12+oblique=-0.32", 0.70),
    Edge=("+pos=0.14+local=0.12+oblique=-0.32", 0.70),
    Tense=("+pos=0.105+local=0.12+oblique=-0.32", 0.91),
)
models.update(
    Aligned=("+skew=-0.0015", 0.7),
    Skew=("+skew=0.0025", 0.7),
    Slant=("+skew=0.0065", 0.7),
    Shift=("+pos=0.115", 0.7),
    Fan=("+pos=0.115+skew=0.0025", 0.7),
    Blend=("+blend=0.25", 0.7),
    Blend65=("+blend=0.65", 0.7),
    FeltAngle=("+blend=0.25+pos=0.105+local=0.12+oblique=-0.32", 0.7),
    FeltNarrow=("+blend=0.65+pos=0.115+local=0.08", 0.7),
    Narrow=("+pos=0.115+local=0.08", 0.7),
)
bases = ["B2", "B5", "B9", "R6", "BR"]
for b in bases:
    models[b] = ("+basis", 0.70)
    for n in ["Inset", "Angle", "Tense"]:
        cfg, scale = models[n]
        models[b + "_" + n] = (cfg + "+basis", scale)


def hz0(k):
    return 440 * 2 ** ((k - 69) / 12)


def energies(y, k):
    x = y.reshape(len(y), -1)
    size = max(8192, 1 << (len(x) - 1).bit_length())
    win = np.hanning(len(x))
    spec = np.mean(abs(np.fft.rfft(x * win[:, None], n=size, axis=0)) ** 2, axis=1)
    hz = np.fft.rfftfreq(size, 1 / 48000)
    total = spec.sum()
    if total <= 0:
        raise ValueError("empty")
    f = hz0(k)

    def frac(band):
        return db(spec[band].sum() / total)

    return dict(
        level=db(total * 2 / (size * sum(win * win))),
        **{
            f"H{j}": frac(abs(hz - f * j) < max(30, 0.015 * j * f)) for j in range(1, 8)
        },
        upper=frac(hz >= 3000),
        air=frac(hz >= 6000),
        centroid=hz @ spec / total,
    )


def contact(tr, k):
    # Entire pulse from MIDI through 12 ms. No Hann fade at the contact.
    a = tr[7200 : 7200 + 576, 0].astype(float)
    z = np.arange(len(a)) / 48000
    f = hz0(k)
    mag = abs(np.exp(-2j * np.pi * f * np.arange(1, 8)[:, None] * z) @ a) ** 2

    def diff(h):
        return db(mag[h - 1] / mag[0])

    return dict(
        peak=a.max(),
        impulse_mNs=a.sum() / 48,
        time_ms=z @ a * 1000 / a.sum(),
        duration_ms=np.count_nonzero(a) / 48,
        **{f"F{j}": diff(j) for j in range(2, 8)},
        work_mJ=np.sum(tr[7200:7776, 2 + 8 : 5 + 8] * tr[7200:7776, 13:16]) / 48,
    )


def radiation(data, plate, pose="seat", lid=True, floor=True, rate=48000):
    # Columns are normal force, moment arm force, action through board and direct.
    ir = kernel(plate, rate, pose, 128, lid, floor)
    out = np.zeros((len(data), 2, 4))
    out[:, :, 3] = data[:, -1:]
    for i, force in enumerate(data[:, :-1].T):
        if force.any():
            branch = 2 if i == data.shape[1] - 2 else int(i >= 8)
            for ear in range(2):
                out[:, ear, branch] += signal.oaconvolve(
                    force, ir[ear, i, : len(data)]
                )[: len(data)]
    return out


def simulate(exe, tmp, k, v, name, end=480, rate=48000):
    spec, scale = models[name]
    stem = Path(tmp) / "shot"
    options = variant(spec) + f"+trace+stages+endMs={end}"
    cmd = [
        exe,
        stem.with_suffix(".tmp"),
        str(rate),
        str(k),
        str(v),
        options,
        str(scale),
    ]
    if "+basis" in spec:
        import os

        cmd.append(Path(os.environ["GRAND_BASIS"]) / (name.split("_")[0] + ".bin"))
    res = subprocess.check_output(cmd, text=True)
    hit = next(
        float(line.split()[-1]) * 1000
        for line in res.splitlines()
        if line.startswith("hit ")
    )
    plate = stem.with_suffix(".plate").read_bytes()
    channels = len(plate.split(b"\n", 1)[0].split()) - 4

    def read(ext, n):
        x = np.fromfile(stem.with_suffix(ext), "<f4").reshape(-1, n).astype(float)
        assert len(x) == end * (rate // 1000) and np.isfinite(x).all()
        return x

    trace, ports = read(".trace", 16), read(".ports", channels)
    assert np.allclose(trace[:, 10:13].sum(axis=1), trace[:, 0], atol=1e-5)
    assert np.allclose(ports[:, :8].sum(axis=1), trace[:, 4], atol=1e-5)
    return plate, ports, trace, hit


def stages(job):
    exe, k, v, name, end, detail = job
    with tempfile.TemporaryDirectory() as tmp:
        tab, ports, tr, work = simulate(exe, tmp, k, v, name, end)
        parts = radiation(ports, tab)
    cap = contact(tr, k)
    assert abs(cap["work_mJ"] - work) < 2e-5
    y = parts.sum(axis=2)
    waves = {"total": y}
    if detail:
        waves.update(
            strike=tr[:, 13:16],
            arrival=tr[:, 1],
            active=tr[:, 2],
            sympathetic=tr[:, 3],
            bridge=tr[:, 4],
            speed=tr[:, 5],
            board=tr[:, 8],
            rotation=tr[:, 9],
            normal=parts[:, :, 0],
            roll=parts[:, :, 1],
            bed=parts[:, :, 2],
            direct=parts[:, :, 3],
            panel=parts[:, :, :3].sum(axis=2),
            wires=parts[:, :, :2].sum(axis=2),
        )
    return rows(k, v, name, waves, end), dict(key=k, velocity=v, model=name, **cap)


def rows(k, v, name, waves, end):
    out = []
    for a, b in [(0, 25), (5, 80), (80, 200), (200, 320), (500, 900), (1100, 1500)]:
        if b + 150 > end:
            continue
        for label, x in waves.items():
            sl = x[(150 + a) * 48 : (150 + b) * 48]
            if not sl.any():
                continue
            out.append(
                dict(
                    key=k,
                    velocity=v,
                    model=name,
                    stage=label,
                    start=a,
                    end=b,
                    **energies(sl, k),
                )
            )
    return out


def batch(exe, root, names, conditions, end=480, detail=False, workers=5):
    jobs = [(exe, k, v, n, end, detail) for n in names for k, v in conditions]
    a, b = [], []
    with cf.ProcessPoolExecutor(workers) as pool:
        for i, (obs, cap) in enumerate(pool.map(stages, jobs)):
            a.extend(obs)
            b.append(cap)
            if i % 12 == 0:
                print(i, cap["model"], cap["key"], flush=True)
    dump(str(root) + ".csv", a)
    dump(str(root) + "-hits.csv", b)


extra = (48, 49, 50, 51, 52, 53, 54, 56, 58, 59, 61, 63, 73, 75)


def reference(ref, out, keys=fit + other):
    obs = []
    for k in keys:
        for v in vel:
            a = (
                np.fromfile(Path(ref) / f"K{k}-V{v}.f32", "<f4")
                .reshape(96000, 2)
                .astype(float)
            )
            obs.extend(rows(k, v, "Pt", {"total": a}, 1800))
    dump(out, obs)


if __name__ == "__main__":
    exe, out = sys.argv[1:3]
    if exe == "Pt":
        reference(sys.argv[3], out, extra if "--extra" in sys.argv else fit + other)
    else:
        batch(
            exe, out, ["Full"], [(k, v) for v in vel for k in fit + other], 1680, True
        )
