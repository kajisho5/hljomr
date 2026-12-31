"""Offline pressure observation for an already-coupled Grand run (NumPy/SciPy).

No second bridge feedback: use the actual resulting forces in STEM.ports.
The recording begins from rest. The final column is the delayed action pressure.
The output is raw little-endian f32 stereo, 48 kHz, without normalization.
Use --grid 5 to reproduce board.rs compiled with --cfg fine, --grid 128 or
greater for rectangular cells with sub-wavelength spacing at lower frequencies.
Use --check-fine STEM.f32 with native-rate, unnormalized, raw Rust stereo from
--cfg fine --cfg pair to check the 25-cell control before writing the output.
A higher grid does not repair missing structural modes or diffraction.
"""
import argparse
import functools
import io
from pathlib import Path

import numpy as np
from scipy import signal, sparse

X, Y = 1.48, 1.17
MASS = X * Y * 5.65 / 4
POSES = ("pair", "wide", "player", "bench", "seat")


def edges(grid):
    if grid == 5:
        return (X * np.array([0, .18, .39, .60, .82, 1]),
                Y * np.array([0, .195, .42, .61, .81, 1]))
    if grid < 8:
        raise ValueError("choose 5 (fine) or at least 8 columns")
    return np.linspace(0, X, grid + 1), np.linspace(0, Y, round(grid * Y / X) + 1)


def rays(x, y, side, rate, pose, lid, floor):
    # Direct, tilted lid, and negative underside image in the floor. Mirror
    # extent, diffraction, listener shadow and directional mics are not modelled.
    if pose == "pair":
        mx, my, mz = .82 + side * .067, .38 + side * .05, .24
    elif pose == "wide":
        mx, my, mz = .66 + side * .185, .46 - .060 * side, .265
    elif pose == "seat":
        mx, my, mz = .70 + side * .08, -.42, .42
    elif pose == "bench":
        mx, my, mz = .82 + side * .16, -.42 - side * .045, .42
    elif pose == "player":
        mx, my, mz = .74 + side * .09, -.28, .47
    else:
        raise ValueError(pose)
    images = [(mx, mz, 1.)]
    if lid:
        slope = .58
        d = (.135 + slope * mx - mz) / (1 + slope ** 2)
        images.append((mx - 2 * slope * d, mz + 2 * d, .49))
    if floor:
        images.append((mx, mz + 1.38, -.53))
    c = (x[1:] + x[:-1]) * .5
    r = (y[1:] + y[:-1]) * .5
    taps = []
    for px, pz, weight in images:
        dist = np.sqrt((c[:, None] - px) ** 2 + (r - my) ** 2 + pz ** 2).ravel()
        time = dist * rate / 343.
        delay = time.astype(np.int64)
        frac = time - delay
        gain = weight * 1.20 / (2 * np.pi * dist)
        taps.extend([(delay, gain * (1 - frac)), (delay + 1, gain * frac)])
    return sparse.csr_matrix((np.concatenate([v for _, v in taps]),
                              (np.concatenate([t for t, _ in taps]),
                               np.tile(np.arange(c.size * r.size), len(taps)))))


def project(table, rate, pose, grid, lid, floor):
    # Exact signed integrals over each cell. Distance is evaluated at its
    # centre. Linear fractional delay is shared with the Rust observation.
    x, y = edges(grid)
    maps = [rays(x, y, ear, rate, pose, lid, floor) for ear in (-1, 1)]
    kx, ky, mult = table[:, 2:5].T
    ax = -np.diff(np.cos(kx[:, None] * x), axis=1) / kx[:, None]
    ay = -np.diff(np.cos(ky[:, None] * y), axis=1) / ky[:, None]
    ax *= mult[:, None]
    chunk = max(1, min(48, 2**22 // (ax.shape[1] * ay.shape[1])))
    for start in range(0, len(table), chunk):
        s = slice(start, start + chunk)
        cells = (ax[s, :, None] * ay[s, None, :]).reshape(len(ax[s]), -1)
        yield table[s], [m @ cells.T for m in maps]


@functools.lru_cache(maxsize=2)
def kernel(plate, rate, pose, grid, lid, floor):
    # d = z^-1, t = tan(pi*f/fs), l = sigma/fs. Eliminate x and v in
    # board.rs. Midpoint velocity per modal force is (1-d²)/(2 M fs D),
    # D = (1-d)² + t²(1+d)² + l(1-d²). The backwards difference fs(1-d)
    # supplies normal acceleration. Do not differentiate the input twice.
    plain, marker, raw = plate.partition(b"#basis-f64le\n")
    tab = np.loadtxt(io.BytesIO(plain), ndmin=2)
    if tab.shape[1] not in (14, 22) or not np.isfinite(tab).all():
        raise ValueError("expected 14 or 22 finite columns in .plate")
    if np.any(tab[:, :5] <= 0) or np.any(tab[:, 0] >= rate / 2):
        raise ValueError("invalid modal frequency, loss, shape or multiplicity")
    t2 = np.tan(np.pi * tab[:, 0] / rate) ** 2
    loss = tab[:, 1] / rate
    den = np.column_stack((1 + t2 + loss, 2 * (t2 - 1), 1 + t2 - loss))
    # Complex conjugate poles. Retain at least 36 natural-log units of
    # amplitude decay after the last image for EACH mode (not the whole note).
    if np.any(den[:, 1] ** 2 >= 4 * den[:, 0] * den[:, 2]):
        raise ValueError("expected underdamped board modes")
    lengths = np.ceil(-72 / np.log(den[:, 2] / den[:, 0])).astype(int)
    num = np.array([1., -1., -1., 1.]) / (2 * MASS)
    ir = None
    i = 0
    blocks = project(tab, rate, pose, grid, lid, floor)
    if marker:
        # The first five columns retain the original spatial basis in
        # columns 2..4. Only the scalar poles and driving gains were remapped.
        basis = np.frombuffer(raw, "<f8").reshape(len(tab),len(tab)+1)
        if not np.array_equal(basis[:, 0], tab[:, 0]) or not np.isfinite(basis).all():
            raise ValueError("inconsistent eigenbasis")
        blocks = list(blocks)
        maps = [np.concatenate([m[ear] for _, m in blocks],axis=1) @ basis[:,1:].T for ear in (0,1)]
        blocks = [(tab,maps)]
    for rows, maps in blocks:
        if ir is None:
            ir = np.zeros((2, tab.shape[1]-5, lengths.max() + 4 + max(map(len, maps))))
        for j, row in enumerate(rows):
            gains = row[5:]
            for ear, matrix in enumerate(maps):
                n = len(matrix) + 4 + lengths[i]
                force = np.zeros(n)
                force[:len(matrix)] = matrix[:, j]
                impulse = signal.lfilter(num, den[i], force)
                for dest, gain in zip(ir[ear], gains):
                    if gain != 0:
                        dest[:n] += gain * impulse
            i += 1
    return ir


def render(stem, rate=48000, pose="pair", grid=128, lid=True, floor=True):
    if rate not in (48000, 96000, 192000):
        raise ValueError("rate must be 48000, 96000, or 192000")
    plate = Path(str(stem) + ".plate").read_bytes()
    ir = kernel(plate, rate, pose, grid, lid, floor)
    data = np.fromfile(str(stem) + ".ports", "<f4").reshape(-1, ir.shape[1]+1).astype(float)
    if not len(data) or not np.isfinite(data).all():
        raise ValueError("empty or nonfinite .ports")
    # The action pressure already includes propagation delay. It is not a
    # plate force and is held fixed in all receiver-position controls.
    y = np.repeat(data[:, -1:], 2, axis=1)
    for p, force in enumerate(data[:, :-1].T):
        if not force.any():
            continue
        for ear in range(2):
            y[:, ear] += signal.oaconvolve(force, ir[ear, p, :len(y)])[:len(y)]
    if rate != 48000:
        y = signal.resample_poly(y, 1, rate // 48000, axis=0)
    if not np.isfinite(y).all() or np.max(np.abs(y)) > np.finfo("f4").max:
        raise FloatingPointError("pressure overflow")
    return y


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("stem")
    parser.add_argument("output", type=Path)
    parser.add_argument("--rate", type=int, default=48000)
    parser.add_argument("--pose", choices=POSES, default="pair")
    parser.add_argument("--grid", type=int, default=128)
    parser.add_argument("--no-lid", action="store_true")
    parser.add_argument("--no-floor", action="store_true")
    parser.add_argument("--check-fine", type=Path, metavar="RUST_F32")
    args = parser.parse_args()
    if args.check_fine is not None:
        expected = np.fromfile(args.check_fine, "<f4").reshape(-1, 2).astype(float)
        if args.rate != 48000:
            expected = signal.resample_poly(expected, 1, args.rate // 48000, axis=0)
        # The reference uses Rust's two receivers even for a different output pose.
        control = render(args.stem, args.rate, "pair", 5, not args.no_lid, not args.no_floor)
        if expected.shape != control.shape or not np.isfinite(expected).all() or not expected.any():
            parser.error("invalid native Rust reference or duration mismatch")
        residual = control - expected
        ratio = np.sqrt(np.sum(residual ** 2) / np.sum(expected ** 2))
        print(f"25 patches: error RMS ratio {ratio:.6g}, peak {np.max(np.abs(residual)):.6g} Pa")
        if ratio > 1e-5:
            parser.error("25-patch mismatch (> -100 dB relative to Rust RMS)")
    audio = render(args.stem, args.rate, args.pose, args.grid, not args.no_lid, not args.no_floor)
    audio.astype("<f4").tofile(args.output)
