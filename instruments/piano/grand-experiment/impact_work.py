"""Per-wire work decomposition under identical prehistories (48 kHz)."""

import subprocess

from impact_study import (
    Path,
    concurrent,
    dump,
    fit,
    models,
    np,
    sys,
    tempfile,
    test,
    variant,
)


def pair(job):
    exe, k, g, name, spec = job
    with tempfile.TemporaryDirectory() as tmp:
        stem = Path(tmp) / "w.tmp"

        def trace(n):
            cmd = [
                exe,
                stem,
                "48000",
                str(k),
                "R" + str(g),
                variant(spec) + "+probe+short+forces+strikes=" + str(n),
                "0.70",
            ]
            lines = subprocess.check_output(cmd, text=True).splitlines()
            hits = [float(s.split()[-1]) for s in lines if s.startswith("hit ")]
            return np.fromfile(stem.with_suffix(".forces"), "<f8").reshape(
                -1, 3, 3
            ), hits

        one, _ = trace(1)
        two, _ = trace(2)
        full, h = trace(3)
    rows = []
    for i, ctrl in ((2, one), (3, two)):
        t = (150 + (i - 1) * g) * 48
        assert np.array_equal(full[: t - 384], ctrl[: t - 384])
        sl = slice(t, t + 1200)
        F, v, z = full[sl].transpose(2, 0, 1)
        v0 = ctrl[sl, :, 1]
        # Work at the wire, in mJ. Control omits all effects of this key event.
        W = (F * (v + F / (2 * z))).sum(axis=0) / 48
        cross = (F * v0).sum(axis=0) / 48
        inc = (F * (v - v0 + F / (2 * z))).sum(axis=0) / 48
        assert abs(W.sum() - 1000 * h[i - 1]) < 6e-7 and np.allclose(W, cross + inc)
        for j in range(3):
            rows.append(
                {
                    "key": k,
                    "gap": g,
                    "model": name,
                    "hit": i,
                    "wire": j,
                    "first": np.flatnonzero(F[:, j])[0],
                    "force": F[:, j].max(),
                    "impulse_mNs": F[:, j].sum() / 48,
                    "baseline_mJ": cross[j],
                    "increment_mJ": inc[j],
                    "work_mJ": W[j],
                }
            )
    return rows


if __name__ == "__main__":
    tasks = [
        (sys.argv[1], k, g, n, s) for k, g in fit + test for n, s in models.items()
    ]
    with concurrent.futures.ProcessPoolExecutor(5) as pool:
        dump(sys.argv[2], [q for a in pool.map(pair, tasks) for q in a])
