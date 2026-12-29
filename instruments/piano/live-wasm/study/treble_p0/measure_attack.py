"""Compare freshly synthesized attacks against local single-note references."""

import csv
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import numpy as np

study = Path(__file__).resolve().parent.parent
sys.path[:0] = [str(study / "decay"), str(study / "paths")]
import review
import run


def envelope(x, rate, onset_ms):
    # Ten ms per frame, one ERB-rate unit per band. Preserve the attack
    # envelope by normalizing all five frames together, once per strike.
    i = round(rate * onset_ms / 1000)
    n = rate // 100
    frames = x[i : i + n * 5].reshape(5, n)
    spec = np.abs(np.fft.rfft(frames * np.hanning(n), n=rate // 10)) ** 2
    hz = np.fft.rfftfreq(rate // 10, 1 / rate)
    mask = (hz >= 50) & (hz <= 16000)
    bands = np.floor(21.4 * np.log10(1 + 0.00437 * hz[mask])).astype(int)
    e = np.stack([np.bincount(bands, w[mask]) for w in spec])
    assert e.sum() > 0 and np.isfinite(e).all()
    return np.sqrt(e / e.sum())


def batch(notes):
    out = []
    rows = [[0, k, v, 1, 1, 1, -1] for k, v in notes]
    ref = []
    for k, v in notes:
        ref.append(envelope(review.original(k, v), 44100, float(valid[k, v]["start"])))
    full = []
    for model in ("1400", "1500", "no64"):
        audio = run.capture((model, 450, rows))
        for j, ((k, v), y) in enumerate(zip(notes, audio)):
            x = y[:, 1].astype(float)
            metrics = run.inspect(x, 48000, k)
            e = envelope(x, 48000, metrics[9])
            dist = np.linalg.norm(ref[j] - e) / np.sqrt(2)
            if model == "1500":
                full.append(e)
            change = np.linalg.norm(full[j] - e) / np.sqrt(2) if model == "no64" else ""
            out.append(
                [
                    k,
                    v,
                    model,
                    round(float(dist), 7),
                    round(float(change), 7) if change != "" else "",
                    metrics[1],
                    metrics[0],
                    metrics[4],
                ]
            )
    return out


if __name__ == "__main__":
    run.wasm, run.capsule, folder = sys.argv[1:]
    review.folder = Path(folder)
    valid = review.reliable()
    keys = sorted(p for p in valid if p[0] >= 77)
    assert len(keys) == 95
    writer = csv.writer(sys.stdout, lineterminator="\n")
    writer.writerow(
        ["key", "v", "model", "distance", "delta64", "attack", "upper", "tail"]
    )
    with ThreadPoolExecutor(3) as pool:
        for group in pool.map(
            batch, [keys[i : i + 10] for i in range(0, len(keys), 10)]
        ):
            writer.writerows(group)
            sys.stdout.flush()
