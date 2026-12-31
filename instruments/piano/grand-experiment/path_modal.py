"""Project all surface modes through the actual delayed radiation operator.
Compare vector sums against the independent force-IR calculation."""

import concurrent.futures as cf
import io
import sys
import tempfile

import numpy as np
from observe import MASS, project
from path_study import db, dump, hz0, radiation, simulate
from scipy import signal


def decompose(job):
    exe, k, pose = job
    with tempfile.TemporaryDirectory() as tmp:
        plate, inputs, _, _ = simulate(exe, tmp, k, 76, "Full", 310)
    normal = radiation(inputs, plate, pose)
    left = 7440
    end = 11040
    x = inputs[6800:end, :-1]
    assert not inputs[:6800].any()
    mask = np.arange(end - left) / 48000
    proj = np.hanning(len(mask)) * np.exp(
        -2j * np.pi * hz0(k) * np.arange(1, 4)[:, None] * mask
    )
    check = proj @ normal[left:end, :, :3].sum(axis=2)
    modes = np.loadtxt(io.BytesIO(plate))
    blocks = []
    for table, mats in project(modes, 48000, pose, 128, True, True):
        forcing = table[:, 5:] @ x.T
        a = np.empty_like(forcing)
        for i, row in enumerate(table):
            t = np.tan(np.pi * row[0] / 48000) ** 2
            d = row[1] / 48000
            a[i] = signal.lfilter(
                np.array([1.0, -1.0, -1.0, 1.0]) / (2 * MASS),
                [1 + t + d, 2 * (t - 1), 1 + t - d],
                forcing[i],
            )
        blocks.append(
            np.stack(
                [
                    signal.fftconvolve(a, m.T, axes=-1)[:, left - 6800 : end - 6800]
                    @ proj.T
                    for m in mats
                ],
                axis=-1,
            )
        )
    y = np.concatenate(blocks)
    amplitude = y.sum(axis=0)
    err = np.linalg.norm(check - amplitude) / np.linalg.norm(check)
    assert err < 1e-6, err
    out = []
    for i in range(3):
        p = (abs(y[:, i]) ** 2).sum(axis=1)
        indices = np.argsort(-p)
        out.append(
            dict(
                key=k,
                pose=pose,
                harmonic=i + 1,
                coherence_dB=db(np.sum(abs(amplitude[i]) ** 2) / p.sum()),
                sum_dB=db(
                    np.sum(abs(amplitude[i]) ** 2) / np.hanning(len(mask)).sum() ** 2
                ),
                effective=p.sum() ** 2 / (p @ p),
                error=err,
                **{f"mode{j + 1}Hz": modes[m, 0] for j, m in enumerate(indices[:3])},
                firstShare=p[indices[0]] / p.sum(),
            )
        )
    return out


if __name__ == "__main__":
    jobs = [
        (sys.argv[1], k, p)
        for p in ("seat", "pair")
        for k in (64, 66, 67, 68, 69, 70, 71, 72)
    ]
    with cf.ProcessPoolExecutor(3) as pool:
        dump(sys.argv[2], [r for a in pool.map(decompose, jobs) for r in a])
