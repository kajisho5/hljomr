import os

"""EXP-PNO-1853. Distinguish contact onset displacement and amplitude from unexplained history.
Absolute MIDI onset controls are used for Pt where available. 2nd attack novelty=real-solo.
Fit time shift and amplitude over 0-40 ms, check out of window at 40-100 ms.
Do not interpret fitted lags as physical contact delays: periodic ambiguity remains.
"""
from restrike import *
from sys import argv


def residual_fit(x, y, i):
    tr = slice(i, i + 40 * 48)
    ev = slice(i + 40 * 48, i + 100 * 48)

    def patch(z, s, shift):
        return z[s.start - shift : s.stop - shift]

    def gain(y):
        return np.clip(np.sum(x[tr] * y) / max(np.sum(y * y), 1.0e-100), 0.0, 2.0)

    def loss(shift):
        u = patch(y, tr, shift)
        return np.sum((x[tr] - gain(u) * u) ** 2)

    shift = min(range(-48, 49), key=loss)
    amp = gain(patch(y, tr, shift))
    ey = y[ev]
    ex = x[ev]
    ay = patch(y, ev, shift)
    return dict(
        lag_samples=shift,
        gain=amp,
        raw_dB=level(ex - ey, ex),
        gain_dB=level(ex - gain(y[tr]) * ey, ex),
        shift_dB=level(ex - ay, ex),
        both_dB=level(ex - amp * ay, ex),
        fitcorr=corr(ex, ay),
    )


def novelty(real, solo, gap, empty=None, second=None):
    """Second onset novelty. second is for one strike only at t = START+gap."""
    i = (START + gap) * 48
    if second is not None:
        y = second if empty is None else second - empty
    else:
        y = np.roll(solo if empty is None else solo - empty, gap * 48, axis=0)
    return residual_fit(real - solo, y, i)


if __name__ == "__main__":
    p = Path(os.environ["GRAND_DATA"]) / "ref"
    empty = read(p / "Pt-Empty.f32")
    for tag, cases in [("train", TRAIN), ("test", TEST)]:
        rows = []
        for k, gap in cases:
            real = read(p / f"Pt-{k}-R{gap}.f32")
            solo = read(p / f"Pt-{k}-Solo.f32")
            second = read(p / f"Pt-{k}-T{START + gap}.f32")
            row = dict(key=k, gap=gap, **novelty(real, solo, gap, empty, second))
            rows.append(row)
            print(*[round(x, 3) for x in row.values()])
        dump(p / f"fit-{tag}.csv", rows)
