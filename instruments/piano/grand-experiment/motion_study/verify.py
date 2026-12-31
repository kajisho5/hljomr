from run import *
import time
from scipy.signal import resample_poly
from ref.restrike import dump
from levels import measure


def job(z):
    k, t, sr = z
    spec = specification("Motion")

    if t == "Stress":
        spec = spec.replace("+dump", "")
    stem = o / f"qc{k}_{t}_{sr}"
    cmd = [str(exe), str(stem.with_suffix(".tmp")), str(sr), str(k), t, spec, "0.70"]
    tic = time.perf_counter()
    text = sp.check_output(cmd, text=True)
    sec = time.perf_counter() - tic
    stem.with_suffix(".txt").write_text(text)
    hits = [s.split() for s in text.splitlines() if s.startswith("hit ")]
    assert len(hits) == ({"Stress": 96, "76": 1, "R251": 9}[t])
    x = np.fromfile(stem.with_suffix(".tmp"), "<f4").reshape(-1, 2)
    assert np.isfinite(x).all()
    r = dict(
        key=k,
        event=t,
        rate=sr,
        hits=len(hits),
        max_N=max(float(s[3]) for s in hits),
        peak_Pa=abs(x).max(),
        sim_sec=sec,
        length_s=len(x) / sr,
    )
    if t != "Stress":
        if sr > 48000:
            x = resample_poly(x.astype(float), 1, sr // 48000, axis=0)
        a = render(stem, rate=sr, pose="pair", grid=5)
        r["error"] = 20 * np.log10(np.linalg.norm(x - a) / np.linalg.norm(x))
        assert r["error"] < -100
        y = render(stem, rate=sr, pose="seat")
        if t == "76":
            r.update(measure(y, k))
        y.astype("<f4").tofile(stem.with_suffix(".f32"))
        for f in [".ports", ".plate"]:
            stem.with_suffix(f).unlink()
    stem.with_suffix(".tmp").unlink()
    print(r, flush=True)
    return r


if __name__ == "__main__":
    with concurrent.futures.ProcessPoolExecutor(3) as pool:
        v = list(
            pool.map(
                job,
                [(68, t, sr) for sr in [48000, 96000, 192000] for t in ["76", "R251"]]
                + [(k, "Stress", 48000) for k in [49, 60, 68, 71, 80]],
            )
        )
    cols = list(dict.fromkeys(k for r in v for k in r))
    dump(dest / "MotionChecks.csv", [{q: r.get(q, "") for q in cols} for r in v])
