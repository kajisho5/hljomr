"""Offline symmetric eigenproblem. Only the selected bridge projections are kept."""

import struct
import subprocess
import sys
from pathlib import Path

import numpy as np
from scipy.linalg import eigh


def solve(exe, layout, n):
    parts = []
    with subprocess.Popen([exe, layout, str(n)], stdout=subprocess.PIPE) as child:
        for _ in range(12):
            size = struct.unpack("<Q", child.stdout.read(8))[0]
            if not size:
                continue
            k = np.empty((size, size))
            m = np.empty_like(k)
            p = np.empty((size, 88))
            for j in range(size):
                row = np.frombuffer(
                    child.stdout.read(8 * (2 * j + 2 + 88)), dtype="<f8"
                )
                k[j, : j + 1], m[j, : j + 1] = row[:-88].reshape(-1, 2).T
                p[j] = row[-88:]
            # Fill the unused triangle as well for the residual test.
            upper = np.triu_indices(size, 1)
            k[upper] = k.T[upper]
            m[upper] = m.T[upper]
            if layout in ("iso", "bare"):
                assert np.count_nonzero(k) == np.count_nonzero(m) == size
                w2 = k.diagonal() / m.diagonal()
                projected = p / np.sqrt(m.diagonal())[:, None]
            else:
                w2, v = eigh(k, m, driver="gvd")
                norm = np.linalg.norm
                assert norm(k @ v - (m @ v) * w2) / norm(k @ v) < 1.0e-9
                assert np.max(abs(v.T @ m @ v - np.eye(size))) < 1.0e-9
                projected = v.T @ p
            assert (w2 > 0).all()
            parts.append(np.column_stack([np.sqrt(w2) / (2 * np.pi), projected]))
        assert child.stdout.read() == b"" and child.wait() == 0
    modes = np.vstack(parts)
    modes = modes[modes[:, 0].argsort()]
    assert modes.shape == (2 * n * n, 89) and np.isfinite(modes).all()
    if layout == "iso":
        a, b = np.meshgrid(
            np.arange(1, n + 1) * np.pi / 1.45, np.arange(1, 2 * n + 1) * np.pi / 1.65
        )
        c = np.sqrt(10.8e9 * 0.009**2 / (12 * (1 - 0.30**2) * 435))
        exact = np.sort((c * (a * a + b * b) / (2 * np.pi)).ravel())
        np.testing.assert_allclose(modes[:, 0], exact, rtol=1.0e-12, atol=0)
    return modes


if __name__ == "__main__":
    exe, folder, *jobs = sys.argv[1:]
    for job in jobs:
        layout, value = job.split("-")
        modes = solve(exe, layout, int(value))
        print(job, len(modes), np.sum(modes[:, 0] <= 10000), modes[0, 0], flush=True)
        np.save(Path(folder) / (job + ".npy"), modes)
