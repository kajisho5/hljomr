"""Launch ablations. Keep the strings, damper, hammer felt and board in motion."""

import concurrent.futures as cf
import subprocess
import sys
import tempfile
from pathlib import Path

import numpy as np
from path_repeat import pairs
from path_study import dump, energies, radiation, variant

variants = {
    "Full": "",
    "Height": "+noVelocity",
    "Clamp": "+recovery=0",
    "Speed": "+reach=0",
    "Neither": "+reach=0+recovery=0",
    "Half": "+reach=0.5",
    "Damped": "+drag=7.5",
}


def run(job):
    exe, k, g, n = job
    with tempfile.TemporaryDirectory() as tmp:
        path = Path(tmp) / "r"
        cmd = [
            exe,
            path.with_suffix(".tmp"),
            "48000",
            str(k),
            "R" + str(g),
            variant(variants[n]) + "+trace+probe+strikes=9",
            "0.7",
        ]
        res = subprocess.check_output(cmd, text=True)
        launches = [
            list(map(float, line.split()[2:4]))
            for line in res.splitlines()
            if line.startswith("launch ")
        ]
        x = np.fromfile(path.with_suffix(".trace"), "<f4").reshape(-1, 8).astype(float)
        inputs = (
            np.fromfile(path.with_suffix(".ports"), "<f4").reshape(-1, 18).astype(float)
        )
        y = radiation(inputs, path.with_suffix(".plate").read_bytes()).sum(axis=2)
    out = []
    assert len(launches) == 9
    for i, (pos, v) in enumerate(launches):
        a = (150 + g * i) * 48
        pulse = x[a : a + 576, 0]
        amp = (
            np.exp(
                -2j
                * np.pi
                * 440
                * 2 ** ((k - 69) / 12)
                * np.arange(1, 4)[:, None]
                * np.arange(576)
                / 48000
            )
            @ pulse
        )
        win = slice(a + 240, a + 3840)
        out.append(
            dict(
                key=k,
                gap=g,
                model=n,
                hit=i + 1,
                height_mm=pos * 1000,
                speed=v,
                time_ms=pulse @ np.arange(576) / (48 * pulse.sum()),
                F3ratio=20 * np.log10(abs(amp[2] / amp[0])),
                F3phase=np.angle(amp[2]),
                F3mNs=abs(amp[2]) / 48,
                active3=energies(x[win, 2], k)["H3"],
                bridge3=energies(x[win, 4], k)["H3"],
                **energies(y[win], k),
            )
        )
    return out


if __name__ == "__main__":
    jobs = [(sys.argv[1], k, g, n) for n in variants for k, g in pairs]
    with cf.ProcessPoolExecutor(5) as pool:
        dump(sys.argv[2], [x for rows in pool.map(run, jobs) for x in rows])
