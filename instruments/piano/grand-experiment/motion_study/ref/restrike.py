import os
import numpy as np
from pathlib import Path

TRAIN = [(60, 251), (65, 251), (68, 251), (71, 251), (68, 197), (68, 311)]
TEST = [(k, 233) for k in (57, 67, 70, 72)]
HITS, START, RELEASE = 9, 150, 3220


def read(path):
    x = np.fromfile(path, "<f4").reshape(-1, 2).astype(float)
    assert x.shape == (192000, 2) and np.isfinite(x).all()
    return x


def level(x, ref):
    a = np.sum(x * x)
    b = np.sum(ref * ref)
    return 10 * np.log10(a / b) if a and b else (-np.inf if b else np.nan)


FS = 48000


def additive(solo, gap, empty=None):
    """Only up to pedal release. Sum a note minus the shared pedal response; add one pedal response."""
    n = RELEASE * 48
    s = np.asarray(solo[:n], dtype=float)
    assert len(s) == n and np.isfinite(s).all()
    x = s.copy()
    unit = s if empty is None else s - empty[:n]
    for i in range(1, HITS):
        dt = 48 * gap * i
        x[dt:] += unit[:-dt]
    return x


def corr(x, y):
    x = x.flatten()
    y = y.flatten()
    return np.corrcoef(x, y)[0, 1]


def compare(x, y):
    c = corr(x, y)
    gain = np.sum(x * y) / np.sum(y * y)
    return dict(
        resid_dB=level(x - y, x),
        corr=c,
        level_dB=level(x, y),
        fit_dB=level(x - gain * y, x),
    )


def windows(gap):
    for i in range(9):
        start = (START + gap * i) * 48
        yield slice(start, start + 4800)


def strikes(real, pred, gap):
    for i, s in enumerate(windows(gap)):
        yield dict(hit=i + 1, **compare(real[s], pred[s]))


def analyze(real, solo, gap, empty=None):
    """real,solo,empty shape (frames, 2), 48 kHz. Compare hits 2 to pedal release and first 100ms per hit."""
    real = np.asarray(real, dtype=float)
    pred = additive(solo, gap, empty)
    assert real.shape[1:] == pred.shape[1:] and len(real) >= len(pred)
    s = slice((START + gap) * 48, len(pred))
    row = compare(real[s], pred[s])
    hits = list(strikes(real, pred, gap))
    row.update(
        first_dB=hits[0]["resid_dB"],
        second_dB=hits[1]["resid_dB"],
        medAtk_dB=np.median([h["resid_dB"] for h in hits[1:]]),
        medAtkCorr=np.median([h["corr"] for h in hits[1:]]),
        medAbsLvl_dB=np.median([abs(h["level_dB"]) for h in hits[1:]]),
    )
    levels = lambda x: np.array(
        [level(x[w], real[: 4800 + START * 48]) for w in windows(gap)]
    )
    a, b = levels(real), levels(pred)
    row.update(
        real_span_dB=np.ptp(a[3:]),
        pred_span_dB=np.ptp(b[3:]),
        span_delta_dB=np.ptp(a[3:]) - np.ptp(b[3:]),
    )
    return row


def table(folder=None, name="Pt", split=TRAIN):
    folder = Path(folder or (Path(os.environ["GRAND_DATA"]) / "ref"))
    p = folder / f"{name}-Empty.f32"
    empty = read(p) if p.exists() else None
    for k, gap in split:
        real = read(folder / f"{name}-{k}-R{gap}.f32")
        solo = read(folder / f"{name}-{k}-Solo.f32")
        meta = dict(name=name, key=k, gap=gap)
        row = dict(**meta, **analyze(real, solo, gap, empty))
        pred = additive(solo, gap, empty)
        row["pedalBias_dB"] = level(pred - additive(solo, gap), pred)
        yield row, [dict(**meta, **m) for m in strikes(real, pred, gap)]


def dump(path, rows):
    import csv

    with Path(path).open("w", newline="", encoding="utf-8-sig") as f:
        out = csv.DictWriter(f, fieldnames=rows[0].keys())
        out.writeheader()
        out.writerows(rows)


def timed(k=68, gap=251):
    """Compare direct MIDI-shifted one-strike renders to sample-shifted control."""
    from control import control

    result, rows, _ = control(k, gap)
    print(result)
    return rows


if __name__ == "__main__":
    from sys import argv

    folder = Path(os.environ["GRAND_DATA"]) / "ref"
    if "--timed" in argv:
        dump(folder / "timingcheck.csv", timed())
    else:
        for tag, cases in [("train", TRAIN), ("test", TEST)]:
            rows, hits = zip(*table(split=cases))
            dump(folder / f"pt-{tag}.csv", rows)
            dump(folder / f"pt-{tag}-hits.csv", sum(hits, []))
            for row in rows:
                print(
                    tag,
                    row["key"],
                    row["gap"],
                    *[round(v, 4) for v in list(row.values())[3:]],
                )
