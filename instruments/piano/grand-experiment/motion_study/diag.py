from measure11 import *


def rms(x):
    return np.sqrt(np.mean(x * x))


def features(x, k, t):
    y = x[7200:103200]
    p = np.sum(abs(np.fft.rfft(y * np.hanning(len(y))[:, None], axis=0)) ** 2, axis=1)
    f = np.fft.rfftfreq(len(y), 1 / 48000)
    f0 = 440 * 2 ** ((k - 69) / 12)
    return {
        f"h{h}": db(
            p[np.abs(f - h * f0) < max(32, 0.023 * f0 * h)].sum()
            / p[np.abs(f - f0) < 30].sum()
        )
        for h in range(2, 8)
    }


v = []
for k, t in [(67, "R233"), (68, "R251"), (68, "Scatter")] + [
    (k, "76") for k in six + [67, 54, 74, 78, 49]
]:
    for n in ["Pt", "Body", "Motion", "Full"]:
        x = read(n, k, t)
        r = dict(key=k, t=t, name=n, **features(x, k, t))
        if t == "76":
            z = feat(x, k, t)
            r.update(**measure(x, k), lr=z["lr"], mono=z["mono"], body_hf=z["body_hf"])
        v.append(r)
cols = list(v[-1])
dump(dest / "Dense.csv", [{q: r.get(q, "") for q in cols} for r in v])
for r in v[:8]:
    print(r["name"], r["key"], *np.round([r["h" + str(i)] for i in range(2, 8)], 2))
for col in ["h6", "h7", "body_hf", "lr", "mono", "H3", "H4"]:
    z = np.array([r[col] for r in v if r["t"] == "76"]).reshape(-1, 4)
    print(
        col,
        "mean",
        np.round(z.mean(0), 2),
        "mae",
        np.round(abs(z - z[:, 0:1]).mean(0), 2),
    )
