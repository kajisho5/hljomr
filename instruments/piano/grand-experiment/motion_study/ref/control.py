import os

"""EXP-PNO-1853. Directly rendered isolated strike for each onset, partial analysis of second-strike residual."""
from restrike import *
from novelty import novelty

p = Path(os.environ["GRAND_DATA"]) / "ref"


def harmonics(k, gap, x, y, delay):
    """x = actual second contribution, y = isolated strike at the actual second MIDI onset.
    For each low partial, use a local spectral peak from y for both stereo vectors.
    Compare 15-100ms; estimate amplitude ratio & phase, after compensating a single broad-band lag.
    """
    lo = 48 * (START + gap + 15)
    hi = 48 * (START + gap + 100)
    w = np.hanning(hi - lo)[:, None]
    nfft = 48000
    a = np.fft.rfft(x[lo:hi] * w, nfft, axis=0)
    b = np.fft.rfft(y[lo:hi] * w, nfft, axis=0)
    power = (abs(b) ** 2).sum(1)
    for h in range(1, 7):
        center = 440 * 2 ** ((k - 69) / 12) * h
        l = round(center * 0.973)
        r = round(center * 1.027) + 1
        f = l + np.argmax(power[l:r])
        z = (a[f] * b[f].conj()).sum() / power[f]
        yield dict(
            key=k,
            gap=gap,
            h=h,
            peak_Hz=f,
            rel_dB=10 * np.log10(power[f] / power.max()),
            mag_dB=level(abs(a[f]), abs(b[f])),
            angle_deg=np.angle(z, deg=True),
            phase_after_delay_deg=np.angle(
                z * np.exp(2j * np.pi * f * delay / FS), deg=True
            ),
        )


def control(k, gap):
    n = RELEASE * 48
    empty = read(p / "Pt-Empty.f32")[:n]
    real = read(p / f"Pt-{k}-R{gap}.f32")[:n]
    solo = read(p / f"Pt-{k}-Solo.f32")[:n]
    pred = additive(solo, gap, empty)
    target = solo.copy()
    rows = []
    for i in range(1, HITS):
        t = START + i * gap
        x = read(p / f"Pt-{k}-T{t}.f32")[:n] - empty
        if i == 1:
            second = x
        target += x
        y = solo - empty
        a = t * 48
        b = START * 48
        e = x[a : a + 4800]

        def probe(delta):
            z = y[b + delta : b + delta + 4800]
            return level(e - z, e)

        lag = min(range(-12, 13), key=probe)
        rows.append(
            dict(
                key=k,
                gap=gap,
                hit=i + 1,
                zero_dB=probe(0),
                best_dB=probe(lag),
                best_delta=lag,
            )
        )
    s = slice((START + gap) * 48, n)
    m = compare(real[s], target[s])
    levels = np.array([level(target[w], solo[:12000]) for w in windows(gap)])
    result = dict(
        key=k,
        gap=gap,
        **m,
        shifted_dB=level(real[s] - pred[s], real[s]),
        timing_dB=level(pred[s] - target[s], real[s]),
        timed_span_dB=np.ptp(levels[3:]),
        real_span_dB=np.ptp(
            [level(real[w], solo[:12000]) for w in list(windows(gap))[3:]]
        ),
    )
    fit = novelty(real, solo, gap, second=second)
    parts = list(harmonics(k, gap, real - solo, second, fit["lag_samples"]))
    return result, rows, parts


if __name__ == "__main__":
    for tag, cases in [("train", TRAIN), ("test", TEST)]:
        result, rows, parts = zip(*(control(k, g) for k, g in cases))
        for r in result:
            print(*[round(v, 3) for v in r.values()])
        dump(p / f"control-{tag}.csv", result)
        dump(p / f"timing-{tag}.csv", sum(rows, []))
        dump(p / f"partials-{tag}.csv", sum(parts, []))
