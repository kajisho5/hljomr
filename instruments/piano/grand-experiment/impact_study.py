"""Compare cold, two-strike and nine-strike pressure, using paired MIDI events."""

import concurrent.futures
import sys
import tempfile
from pathlib import Path

import numpy as np
from impact import db, dump, metrics, power, simulate, slice_at, trial, variant

fit = [(67, g) for g in (232, 233, 234, 250, 251, 252)] + [
    (68, g) for g in (232, 233, 234, 250, 251, 252)
]
test = [(k, 251) for k in (60, 65, 69, 71)] + [(k, 233) for k in (57, 70, 72)]

extra = [(k, g) for k in (59, 62, 64, 66, 74) for g in (250, 252)]
brake = {"Brake": "+reverse+carry=0.25"}


def held(f):
    return f"+held+carry=0+pivot={f}+drag={4 * np.pi * f}"


pilot = {
    "Full": "",
    "Fixed": "+reach=0",
    "Low": "+reach=0.23",
    "Old": "+reach=1+zeroReturn=2",
    "Back": "+reverse",
    "BackHalf": "+reverse+reach=0.5",
    "Height": "+reach=-1",
    "HeightHalf": "+reach=-0.5",
    "Slow": held(2),
    "Med": held(3.5),
    "Fast": held(5),
}
models = {n: pilot[n] for n in ["Full", "Back", "Med"]}


def read(path, k, g):
    def audio(t):
        return (
            np.fromfile(Path(path) / f"Pt-{k}-{t}.f32", "<f4")
            .reshape(-1, 2)
            .astype(float)
        )

    return audio("Solo"), audio(f"Two{g}"), audio(f"R{g}")


def measures(k, g, s, a, b):
    q = metrics(a, b, g)
    for t, tag in [(5, "early"), (g, "late")]:
        win = np.hanning(1680) * np.exp(
            -2j * np.pi * 440 * 2 ** ((k - 69) / 12) * np.arange(1680) / 48000
        )
        u = win @ slice_at(s, 150 + g + t)
        v = win @ slice_at(a - s, 150 + g + t)
        z = win @ slice_at(s, 150 + t)
        q[tag + "_angle12"] = np.angle(np.vdot(u, v), deg=True)
        q[tag + "_angle2"] = np.angle(np.vdot(z, v), deg=True)
        q[tag + "_shift2"] = db(power(abs(v)) / power(abs(z)))
    times = [150 + i * g for i in range(9)]
    levels = np.array([db(power(slice_at(b, t))) for t in times])
    rise = levels[3:] - [db(power(slice_at(b, t, -38, -8))) for t in times[3:]]
    q.update(
        late_mean=levels[3:].mean() - levels[0],
        late_std=levels[3:].std(),
        late_min=rise.min(),
        late_rise=rise.mean(),
        peak=abs(b).max(),
    )
    return q


def job(args):
    exe, ref, k, g, specs = args
    out = []

    def add(n, s, a, b, contacts):
        assert np.isfinite(b).all()
        q = measures(k, g, s[: len(a)], a, b)
        d = dict(
            key=k,
            gap=g,
            group="fit" if (k, g) in fit else ("extra" if (k, g) in extra else "test"),
            model=n,
            **q,
        )
        for i in range(1, 4):
            d[f"contact{i}"] = "" if contacts is None else contacts[i - 1, 1]
            d[f"work{i}"] = "" if contacts is None else contacts[i - 1, -1] * 1e3
        out.append(d)

    if ref != "-":
        add("Pt", *read(ref, k, g), None)
    with tempfile.TemporaryDirectory() as tmp:
        solo = simulate(exe, tmp, k, g, variant(""), 1)[0]
        for n, p in specs.items():
            a = simulate(exe, tmp, k, g, variant(p), 2)[0]
            b, _, h, *_ = simulate(exe, tmp, k, g, variant(p), 9, False)
            assert np.allclose(
                solo[: (150 + g - 8) * 48], a[: (150 + g - 8) * 48], rtol=0, atol=1e-10
            )
            assert np.allclose(
                a[: (150 + 2 * g - 8) * 48],
                b[: (150 + 2 * g - 8) * 48],
                rtol=0,
                atol=1e-10,
            )
            add(n, solo, a, b, h)
    return out


def compare(exe, ref, path, specs, conditions=fit + test):
    with concurrent.futures.ProcessPoolExecutor(5) as pool:
        results = []
        for rows in pool.map(job, [(exe, ref, k, g, specs) for k, g in conditions]):
            results.extend(rows)
            print(
                rows[0]["key"],
                rows[0]["gap"],
                np.round([r["delta"] for r in rows], 2),
                flush=True,
            )
    dump(path, results)


def explore(exe, path):
    tasks = [(exe, k, g, p) for p in pilot.values() for k, g in fit]
    reverse = {v: k for k, v in pilot.items()}
    with concurrent.futures.ProcessPoolExecutor(5) as pool:
        results = list(pool.map(trial, tasks))
    for q in results:
        q["model"] = reverse[q["model"]]
    dump(path, results)


if __name__ == "__main__":
    exe, ref, out = sys.argv[1:4]
    folder = Path(out)
    folder.mkdir(exist_ok=False)
    explore(exe, folder / "Pilot.csv")
    compare(exe, ref, folder / "Long.csv", models)
    compare(exe, ref, folder / "Brake.csv", brake)
    compare(exe, ref, folder / "Extra.csv", {**models, **brake}, extra)
