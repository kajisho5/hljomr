from run import *
from scipy.signal import butter, sosfiltfilt, hilbert

for k in train:
    row = []
    for n in ["Pt", "Body", "Motion", "Full"]:
        f = 440 * 2 ** ((k - 69) / 12)
        x = read(n, k)[7200 : 7200 + 48000]
        a = hilbert(
            sosfiltfilt(
                butter(4, [f - 40, f + 40], fs=48000, output="sos", btype="bandpass"),
                x,
                axis=0,
            ),
            axis=0,
        )
        l = a[48 * 50 : 48 * 260]
        r = a[48 * 51 : 48 * 261]
        ff = (
            np.angle(np.sum(r * l.conj()) * np.exp(-2j * np.pi * f / 1000))
            * 1000
            / (2 * np.pi)
        ) + f
        row.append(ff)
    print(
        k,
        round(f, 2),
        *np.round(row, 2),
        "difference cents",
        round(1200 * np.log2(row[0] / row[-1]), 2),
        "phase diff",
        round((row[0] - row[-1]) * 0.233 * 360, 2),
    )
