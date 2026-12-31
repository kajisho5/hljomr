from run import *
from scipy.signal import find_peaks

for k, t in [(67, "R233"), (68, "R251"), (68, "76"), (60, "Touch"), (68, "Scatter")]:
    for n in ["Pt", "Motion", "Body"]:
        y = read(n, k, t)[7200:]
        y = y[: 48000 * 2] if t != "76" else y[:24000]
        p = np.sum(abs(np.fft.rfft(y * np.hanning(len(y))[:, None], axis=0)) ** 2, 1)
        f = np.fft.rfftfreq(len(y), 1 / 48000)
        ix = find_peaks(p, distance=70 * len(y) / 48000)[0]
        peaks = sorted(ix, key=lambda i: -p[i])[:6]
        print(
            k,
            t,
            n,
            *(str(round(f[i])) + "/" + str(round(db(p[i] / max(p)))) for i in peaks),
        )
