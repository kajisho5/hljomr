"""Offline key release experiment. Python 3.12+, numpy, scipy."""

import concurrent.futures as cf
import sys
import tempfile
from pathlib import Path

import numpy as np
from impact import dump, metrics, power, simulate, slice_at, variant
from impact_study import held
from release_cases import cases, label

models = {"Full": "", "Med": held(3.5), "Back": "+reverse"}
models.update(
    Pad="+pad",
    Jack="+pad+partial=0.65",
    Light="+pad+padSec=0.00028",
    Fast="+pad+unload=0.065",
    Lift="+travel",
    Both="+pad+travel",
)
elastic = {
    "M6": "+maxwell+tau=0.006+deflection=2",
    "M12": "+maxwell+tau=0.012",
    "M24": "+maxwell+tau=0.024",
    "M12x": "+maxwell+tau=0.012+deflection=2",
    "Steady": "+maxwell+tau=0.012+deflection=2+ratio=1",
}
models.update(elastic)
rebound = {
    "Drive": "+check=0.05",
    "Return": "+check=0.05+reverse",
    "Soft": "+check=0.05+reverse+drag=6",
    "Relax": "+maxwell+tau=0.012+deflection=2+check=0.05",
    "Bias": "+reverse+drag=1.25",
}
models.update(rebound)
bracket = {f"Pivot{i}": f"+check=0.05+pivot={i / 10}" for i in [85, 90, 105, 115]}
models.update(bracket)


def angle(k, x, y):
    win = np.hanning(len(x)) * np.exp(
        -2j * np.pi * 440 * 2 ** ((k - 69) / 12) * np.arange(len(x)) / 48000
    )
    return np.angle(np.vdot(win @ x, win @ y), deg=True)


def observe(c, name, a, b, h=None, l=None):
    k, g, f, s, p = c[:5]
    t = 150 + 2 * g
    assert np.isfinite(a).all() and np.isfinite(b).all()
    prior = np.max(abs(a[: (t - 10) * 48] - b[: (t - 10) * 48]))
    assert prior < 1e-6, prior
    r = slice_at(b, t) - slice_at(a, t)
    base = slice_at(b, 150)
    d = dict(
        key=k,
        gap=g,
        firstGate=f,
        gate=s,
        pedal=p,
        model=name,
        **metrics(a, b, g),
        phi=angle(k, base, r),
        preMax=prior,
    )
    if len(b) > 48 * (150 + 8 * g + 80):
        x = np.stack([slice_at(b, 150 + i * g, 0, 80).ravel() for i in range(3, 9)])
        unit = x / np.linalg.norm(x, axis=1, keepdims=True)
        levels = 10 * np.log10(np.mean(x * x, axis=1) / power(slice_at(b, 150, 0, 80)))
        d.update(
            lateMean=levels.mean(),
            lateStd=levels.std(),
            lateSpan=np.ptp(levels),
            similarity=np.mean((unit[1:] * unit[:-1]).sum(axis=1)),
            peak=np.max(abs(b)),
        )
    for i in (1, 2):
        for k2, v in zip(
            ["hit", "mJ", "mm", "speed"],
            [""] * 4
            if h is None
            else [h[i, 1], 1000 * h[i, -1], 1000 * l[i, 1], l[i, 2]],
        ):
            d[k2 + str(i + 1)] = v
    if "lateStd" in d:
        d["lateWorkStd"] = "" if h is None else np.std(h[3:, -1]) * 1000
    if len(c) > 5:
        d["velocity"] = c[5]
    return d


def reference(ref, c, repeat=None):
    def read(n):
        return (
            np.fromfile(Path(ref) / (label(*c, n) + ".f32"), "<f4")
            .reshape(192000, 2)
            .astype(float)
        )

    a, b = read(2), read(9)
    until = (150 + 2 * c[1] - 10) * 48
    if repeat is not None and np.max(abs(a[:until] - b[:until])) >= 1e-6:
        print("Rechecking inconsistent pair", c)
        return reference(repeat, c)
    return observe(c, "Pt", a, b)


def run(job):
    exe, c, name, short = job
    k, g, f, s, p = c[:5]
    vel = c[5] if len(c) > 5 else 76
    opts = variant(models[name] + f"+gates+gate1={f}+gate2={s}+cc64={p}+midiVel={vel}")
    with tempfile.TemporaryDirectory() as tmp:
        a = simulate(exe, tmp, k, g, opts, 2)[0]
        b, _, h, l, _ = simulate(exe, tmp, k, g, opts, 9, short)
        return observe(c, name, a, b, h, l)


def main(exe, path, names, conditions, short=False, workers=4):
    jobs = [(exe, c, n, short) for n in names for c in conditions]
    with cf.ProcessPoolExecutor(workers) as pool:
        data = []
        for i, d in enumerate(pool.map(run, jobs)):
            data.append(d)
            if i % 6 == 0:
                print(
                    i, d["model"], d["key"], d["gap"], round(d["delta"], 2), flush=True
                )
        dump(path, data)


if __name__ == "__main__":
    exe, out, *names = sys.argv[1:]
    if exe == "Pt":
        dump(out, [reference(names[0], c, *names[1:]) for c in cases()])
    else:
        main(exe, out, names, list(cases()))
