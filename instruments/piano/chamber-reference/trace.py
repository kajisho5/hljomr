"""EXP-PNO-1782. Run from an unused output directory with Python >=3.10, NumPy."""
import csv
import sys
import subprocess as sp
import tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import numpy as np

KEYS = [33, 36, 48, 55, 57, 60, 65, 68, 69, 70, 71, 72, 73, 76, 84, 96]
TESTS = [(k, "full", 96000) for k in KEYS]
TESTS += [(k, m, 96000) for k in [57, 60, 68, 71] for m in ["locked", "vertical", "light", "slow"]]
TESTS += [(k, "full", sr) for k in [68, 71] for sr in [48000, 192000, 384000]]
DURATION = 8.3
MARKS = [0.1, 0.5, 1, 2, 3, 4, 8, 8.2]


def run(spec):
    key, model, sr = spec
    with tempfile.TemporaryDirectory() as temp:
        path = Path(temp) / "states.csv"
        args = [sys.argv[1], str(key), "76", str(sr), str(DURATION), model]
        x = sp.run(args + [str(path)], check=True, capture_output=True)
        if spec == (68, "full", 96000):
            plain = sp.run(args, check=True, capture_output=True)
            assert x.stdout == plain.stdout and x.stderr == plain.stderr
        meta = np.array([float(v) for v in x.stderr.split(b",")])
        y = np.frombuffer(x.stdout, dtype="<f4").reshape(-1, 4)[:, :2]
        assert np.isfinite(y).all()
        a = np.loadtxt(path, delimiter=",", skiprows=1)
    npol = 1 if model == "vertical" else 2
    a = a.reshape(-1, int(meta[0]), 6, npol, a.shape[-1])
    # Each time slice contains the same board state on every modal row.
    assert np.all(a[:, 0, 0, 0, 0] == np.arange(1, len(a) + 1) * (sr // 40))
    t = a[:, 0, 0, 0, 0] / sr
    h = np.arange(1, 7)
    centers = h * meta[2] * np.sqrt((1 + h * h * meta[3]) / (1 + meta[3]))
    radius = sr // 10
    window = np.hanning(2 * radius)
    freqs = np.fft.rfftfreq(len(window), 1 / sr)
    bins = [np.flatnonzero(abs(freqs - c) < min(20., 0.36 * meta[2])) for c in centers]
    # Weighted force amplitude inferred from z and v, t = state endpoint.
    # Derive T/k from the real midpoint force would be singular near zeros.
    # Modal mass is identical across this key's strings, so force amplitude
    # is proportional to the port times sqrt(E) / omega.
    port = np.ones((1, a.shape[1], 1, npol))
    if npol > 1:
        side = np.arange(a.shape[1]) - 0.5 * (a.shape[1] - 1)
        port[0, :, 0, 1] = 0.16 + 0.025 * side
    z = port * np.sqrt(a[..., 8]) / a[..., 4] * np.exp(1j * a[..., 7])
    coherence = abs(z.sum(axis=(1, 3))) / np.maximum(abs(z).sum(axis=(1, 3)), 1e-40)
    # Columns 8..10: string energy, cumulative string heat, signed board work.
    state = a[..., 8:11].sum(axis=(1, 3))
    residual = a[..., 8:11].sum(axis=-1)
    drift = np.max(abs(residual[3:] - residual[3])) / meta[4]
    assert drift < 1e-8 and meta[8] < 1e-8
    rows = []
    for i in range(3, len(t) - 3, 2):
        index = round(t[i] * sr)
        frame = y[index - radius:index + radius]
        spec2 = np.fft.rfft(frame * window[:, None], axis=0)
        power = np.sum(abs(spec2)**2, axis=1) * 2 / (len(window) * (window @ window))
        band = np.array([power[j].sum() for j in bins])
        if not rows:
            e0 = state[i, :, 0]
            band0 = band
        edb = 10 * np.log10(state[i, :, 0] / e0)
        outdb = 10 * np.log10(band / band0)
        for j in range(6):
            rows.append([*spec, t[i], j+1, *state[i, j], coherence[i,j], band[j], edb[j], outdb[j]])
    snapshots = a[np.isin(t, MARKS)].reshape(-1, a.shape[-1])
    return rows, snapshots, [*spec, meta[8], drift, meta[4]]


def table(f, header):
    w = csv.writer(f)
    w.writerow(header.split(","))
    return lambda row: w.writerow([format(x, ".12g") if isinstance(x, float) else x for x in row])


def main():
    out = Path(sys.argv[2])
    out.mkdir(parents=True, exist_ok=True)
    prefix = "key,model,sr,"
    with (out / "decay.csv").open("x", newline="") as f, (out / "states.csv").open("x", newline="") as g, (out / "audit.csv").open("x", newline="") as h:
        curve = table(f, prefix + "s,H,E_J,heat_J,to_board_J,coherence,stereo_band_power,dE_dB,dOut_dB")
        states = table(g, prefix + "sample,string,polar,H,Hz,q_m,v_ms,phase_rad,E_J,heat_J,to_board_J,force_N,B_m,V_ms,board_J,board_heat_J")
        audit = table(h, prefix + "total_residual,postcontact_residual,E0_J")
        with ThreadPoolExecutor(2) as pool:
            for rows, snapshots, checks in pool.map(run, TESTS):
                for row in rows:
                    curve(row)
                for row in snapshots:
                    states([*checks[:3], *row])
                audit(checks)
                print(*checks, flush=True)


if __name__ == "__main__":
    main()
