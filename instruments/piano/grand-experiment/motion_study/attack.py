from run import *
from ref.restrike import TRAIN, TEST, dump
from scipy.signal import butter, sosfiltfilt


def rms(x):
    return db(np.mean(x * x))


def measure(x, gap):
    x = x[:154560]
    hn = sosfiltfilt(butter(4, 180, fs=48000, output="sos"), x, axis=0)
    hf = sosfiltfilt(butter(4, 1800, fs=48000, btype="high", output="sos"), x, axis=0)
    for i in range(9):
        t = 48 * (150 + i * gap)

        def w(y, a, b):
            return y[t + 48 * a : t + 48 * b]

        def l(y, a, b):
            return rms(w(y, a, b))

        body = l(x, 40, 100)
        r = dict(
            hit=i + 1,
            pre=l(x, -38, -8) - body,
            on=l(x, 0, 10) - body,
            peak=l(x, 10, 30) - body,
            low=l(hn, -5, 35) - body,
            high=l(hf, 0, 35) - body,
            highTail=l(hf, 60, 100) - body,
            rise=l(x, 0, 35) - l(x, -38, -8),
            hfRise=l(hf, 0, 35) - l(hf, -38, -8),
            decay=l(x, 130, 170) - body,
        )
        yield r


rr = []
for k, g in TRAIN + TEST:
    for n in ["Pt", "Body", "Motion", "Full"]:
        try:
            x = read(n, k, "R" + str(g))
        except FileNotFoundError:
            continue
        for r in measure(x, g):
            rr.append(dict(key=k, gap=g, name=n, **r))
dump(dest / "Attacks.csv", rr)
for pair in [None, (67, 233), (68, 251)]:
    print(pair, "pre/on/peak/low/high/highTail/rise/hfRise/decay")
    for n in ["Pt", "Body", "Motion", "Full"]:
        a = np.array(
            [
                list(q.values())[4:]
                for q in rr
                if q["name"] == n
                and q["hit"] >= 4
                and (pair is None or (q["key"], q["gap"]) == pair)
            ]
        )
        print(n, len(a), *np.round(np.median(a, axis=0), 2))
