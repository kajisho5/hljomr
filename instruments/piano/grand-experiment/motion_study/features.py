import numpy as np


def db(x):
    return 10 * np.log10(np.maximum(x, 1e-26))


def level(x):
    return db(np.mean(x * x))


def cut(x, a, b):
    return x[7200 + round(a * 48000) : 7200 + round(b * 48000)]


def feat(x, k, t):
    mono = db(np.mean(x.mean(1) ** 2) / np.mean(x * x))
    lr = np.corrcoef(x.T)[0, 1]
    r = dict(level=level(x), mono=mono, lr=lr)
    if t in ["Repeat", "Touch", "Scatter"]:
        times = (
            [0, 0.251, 0.499, 0.762, 0.998, 1.264, 1.521, 1.77, 2.005]
            if t == "Scatter"
            else np.arange(9) * (0.251 if t == "Repeat" else 0.33)
        )
        y = np.array([cut(x, z, z + 0.10) for z in times])
        l = db(np.mean(y * y, axis=(1, 2)))
        return dict(
            **r,
            span=np.ptp(l),
            late_span=np.ptp(l[3:]),
            corr=np.median(np.diag(np.corrcoef(y.reshape(9, -1)), 1)),
            **{f"hit{i + 1}": v - l[0] for i, v in enumerate(l)},
        )
    ref = level(cut(x, 0.04, 0.1))
    for a, b, name in [
        (-0.01, 0, "pre"),
        (0, 0.01, "on"),
        (0.01, 0.03, "edge"),
        (0.04, 0.1, "body"),
        (0.2, 0.45, "early"),
        (0.6, 0.7, "release"),
        (0.95, 1.05, "one"),
        (1.5, 1.65, "mid"),
        (2.95, 3.05, "three"),
        (4.5, 5.0, "tail"),
    ]:
        seg = cut(x, a, b)
        r[name] = level(seg) - ref
        power = np.sum(
            abs(np.fft.rfft(seg * np.hanning(len(seg))[:, None], axis=0)) ** 2, axis=1
        )
        f = np.fft.rfftfreq(len(seg), 1 / 48000)
        r[name + "_hf"] = db(power[f >= 2500].sum() / max(1e-26, power.sum()))
    if not t.isnumeric():
        return r
    f0 = 440 * 2 ** ((int(k) - 69) / 12)
    times = [0.1, 0.25, 0.5, 0.75, 1.0, 1.5, 2.0, 2.5, 3.0, 3.5, 4.0, 4.6]
    y = np.array([cut(x, h - 0.05, h + 0.05) for h in times])
    p = np.sum(
        abs(np.fft.rfft(y * np.hanning(4800)[None, :, None], axis=1)) ** 2, axis=2
    )
    bins = np.arange(p.shape[1]) * 10
    h = db(np.array([p[:, abs(bins - f0 * i) < 25].sum(axis=1) for i in range(1, 9)]))
    for i, hh in enumerate(h):
        for j, tm in enumerate(times):
            r[f"H{i + 1}_{tm}"] = hh[j] - (hh[0] if j else h[0, 0])
    return r
