"""Reallocate part of the uniform panel mass to the bridge or ribs."""

import io
import sys
import tempfile
from pathlib import Path

import numpy as np
from path_study import dump, simulate
from scipy.linalg import eigh


def generate(exe, folder):
    folder.mkdir(exist_ok=False)
    with tempfile.TemporaryDirectory() as tmp:
        plate, *_ = simulate(exe, tmp, 67, 76, "Full", 300)
    modes = np.loadtxt(io.BytesIO(plate))
    assert np.all(modes[:, 4] == 1.0)
    n = len(modes)
    a, b = modes[:, 2:4].T

    def gram(x, y):
        w = 2 * np.sin(x[:, None] * a) * np.sin(y[:, None] * b)
        return w.T @ w / len(w)

    t = (np.arange(256) + 0.5) / 256
    k = 46 + 45 * t - 60
    bridge = gram(0.697 + 0.012 * k, 0.622 - 0.010 * k)
    # Regular ribs following y, with small skew. Positive masses,
    # all use identical normalized line quadrature.
    x, y = np.meshgrid(np.linspace(0.12, 1.36, 10), 0.03 + 1.11 * t)
    ribs = gram((x + 0.095 * (y - 0.585)).ravel(), y.ravel())
    d = modes[:, 0] ** 2
    info = []
    for name, m, r in [
        ("B2", 0.02, 0),
        ("B5", 0.05, 0),
        ("B9", 0.09, 0),
        ("R6", 0, 0.06),
        ("BR", 0.035, 0.045),
    ]:
        M = (1.0 - m - r) * np.eye(n) + m * bridge + r * ribs
        eig, U = eigh(np.diag(d), M)
        norm = np.max(abs(U.T @ M @ U - np.eye(n)))
        err = np.linalg.norm(d[:, None] * U - (M @ U) * eig) / np.linalg.norm(
            d[:, None] * U
        )
        assert eig.min() > 0 and err < 1e-10 and norm < 1e-10
        np.column_stack((np.sqrt(eig), U.T)).astype("<f8").tofile(
            folder / (name + ".bin")
        )
        info.append(
            {
                "model": name,
                "bridgeFraction": m,
                "ribFraction": r,
                "modes": n,
                "lowest": np.sqrt(eig[0]),
                "highest": np.sqrt(eig[-1]),
                "massError": norm,
                "eigenError": err,
            }
        )
    dump(folder / "basis.csv", info)


if __name__ == "__main__":
    generate(sys.argv[1], Path(sys.argv[2]))
