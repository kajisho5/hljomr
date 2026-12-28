"""Inspect the chromatic keyboard in the 48 kHz CLAP host, without WAV export."""
from pathlib import Path
import json
import numpy as np
from check_velocity import FFT, VELOCITIES, WINDOW, spectrum

ROOT = Path("results")


def read(key, v):
    path = ROOT / f"register-{key}-{v}.f32"
    x = np.fromfile(path, "<f4").astype(float)
    assert len(x) == FFT and np.isfinite(x).all(), path
    assert 0 < abs(x).max() < .95 and not np.any(x[:576]), path
    onset = int(np.flatnonzero(abs(x) > 1e-8)[0])
    attack = x[onset:onset + WINDOW]
    assert len(attack) == WINDOW, path
    center, upper = spectrum(key, attack, 48000)
    return dict(velocity=v, onset=onset, rms_dbfs=float(10*np.log10(np.mean(attack**2))),
                centroid_hz=center, upper_db=upper, peak=float(abs(x).max()))


def main():
    keys = np.arange(21, 109)
    rows = {int(k): [read(k, v) for v in VELOCITIES] for k in keys}
    (ROOT / "register.json").write_text(json.dumps(rows, indent=2)+"\n")

    def column(name):
        return np.array([[r[name] for r in group] for group in rows.values()])

    level = column("rms_dbfs")
    centroid = column("centroid_hz")
    high = column("upper_db")
    f0 = 440 * 2**((keys - 69) / 12)
    # A semitone in pitch alone must not count as a change in spectral shape.
    relative = 12 * np.log2(centroid / f0[:, None])
    for metric, values in [("level (dB)", level), ("relative centroid (semitones)", relative)]:
        gap = abs(np.diff(values, axis=0))
        i, j = np.unravel_index(gap.argmax(), gap.shape)
        print(f"{metric}: maximum {gap.max():.3f} at {keys[i]}→{keys[i+1]}, "
              f"v={VELOCITIES[j]}, p95={np.percentile(gap, 95):.3f}, mean={gap.mean():.3f}")
        print("Non-increasing across velocities:", keys[(np.diff(values, axis=1) <= 0).any(axis=1)])
    print("No upper-band increase:", keys[high[:, -1] <= high[:, 0]])
    print("Peak:", column("peak").max())
    assert (np.diff(level, axis=1) > 0).all(), "velocity reversal"
    assert abs(np.diff(level, axis=0)).max() < 3., "adjacent level change"
    assert abs(np.diff(relative, axis=0)).max() < 6., "adjacent centroid change"
    assert (np.diff(centroid, axis=1) > 0).all(), "centroid reversal"


if __name__ == "__main__":
    main()
