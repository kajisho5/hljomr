"""Check format parity, then measure level and spectrum of the first 100 ms."""
import argparse
import json
from pathlib import Path
import numpy as np

ROOT = Path("results")
RATE, FFT, WINDOW = 48000, 8192, 4800
VELOCITIES = (24, 52, 87, 120)


def spectrum(key, attack, rate):
    """Normalized power measures for 100 ms at either host or audition rate."""
    size = FFT * rate // RATE
    freq = np.fft.rfftfreq(size, 1 / rate)
    power = abs(np.fft.rfft(attack * np.hanning(len(attack)), size))**2
    power /= power.sum()
    f0 = 440 * 2**((key - 69) / 12)
    return float(freq @ power), float(10*np.log10(power[freq > 2.5*f0].sum()))


def measure(key, velocity, layers):
    mode = "layer" if layers else "probe"
    path = ROOT / f"{mode}-{key}-{velocity}.f32"
    x = np.fromfile(path, "<f4").astype(float)
    assert len(x) == (115200 if layers else FFT) and np.isfinite(x).all(), path
    assert 0 < np.max(np.abs(x)) < .95 and not np.any(x[:576]), path
    if not layers:
        peer = np.fromfile(ROOT / ("vst-" + path.name), "<f4")
        np.testing.assert_array_equal(x, peer, err_msg=str(path))
    start = int(np.flatnonzero(abs(x) > 1e-8)[0])
    attack = x[start:start + WINDOW]
    assert len(attack) == WINDOW
    centroid, upper = spectrum(key, attack, RATE)
    return dict(velocity=velocity, onset=start,
                rms_dbfs=float(10*np.log10(np.mean(attack**2))),
                centroid_hz=centroid, upper_db=upper)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--layers", action="store_true", help="inspect all 49 CLAP audition keys")
    layers = parser.parse_args().layers
    results = {}
    reversals = []
    for key in range(36, 85, 1 if layers else 12):
        rows = [measure(key, v, layers) for v in VELOCITIES]
        results[key] = rows
        # A scalar gain alone cannot move either normalized spectral measure.
        delta = rows[-1]["upper_db"] - rows[0]["upper_db"]
        print(f"MIDI {key}, upper band change {delta:+.2f} dB, "
              f"centroid {rows[0]['centroid_hz']:.1f} -> {rows[-1]['centroid_hz']:.1f} Hz")
        assert all(a["rms_dbfs"] < b["rms_dbfs"] for a, b in zip(rows, rows[1:])), key
        assert rows[0]["centroid_hz"] < rows[-1]["centroid_hz"] and delta > 0, key
        if any(a["centroid_hz"] >= b["centroid_hz"] for a, b in zip(rows, rows[1:])):
            reversals.append(key)
        if key % 12 == 0:
            assert key not in reversals and delta > 3., key
    print("Non-monotonic centroid at intermediate strengths:", reversals)
    dest = "velocity-layers.json" if layers else "velocity.json"
    (ROOT / dest).write_text(json.dumps(results, indent=2)+"\n")


if __name__ == "__main__":
    main()
