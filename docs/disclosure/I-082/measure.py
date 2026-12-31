"""Render the koto and measure it. measure.py RENDER_PROGRAM OUTPUT_FOLDER"""
import csv
import hashlib
import subprocess
import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
STRINGS = (50, 55, 57, 58, 62, 63, 67, 69, 70, 74, 75, 79, 81)
# Partials 1 to 9 of a real koto playing 220 Hz, in dB below the strongest.
# Read by eye from figure 7 of Coaldrake (ISMA 2019), about 2 dB either way.
REAL = (-9, 0, -4, -4, -7, -1, -4, -6, -7)
RATE = 48000


def render(program, out, name, lines, *options):
    if lines:
        (out / f"{name}.txt").write_text(lines)
    score = out / f"{name}.txt" if lines else HERE / f"{name}.txt"
    subprocess.run([program, score, out / f"{name}.wav", *options], check=True, stdout=subprocess.DEVNULL)
    data = (out / f"{name}.wav").read_bytes()
    data = data[data.index(b"data") + 8:]
    return np.frombuffer(data, "<f4").reshape(-1, 2).astype(float), hashlib.sha256(data).hexdigest()


def pitch(mono, hz):
    """Interpolated peak of the first partial, one second after the pluck, in cents."""
    part = mono[RATE:RATE + 16384] * np.hanning(16384)
    size = 16384 * 8
    power = np.abs(np.fft.rfft(part, size))
    low = int(hz * 0.96 * size / RATE)
    k = low + int(np.argmax(power[low:int(hz * 1.05 * size / RATE)]))
    a, b, c = np.log(power[k - 1:k + 2])
    return 1200 * np.log2((k + (a - c) / (2 * (a - 2 * b + c))) * RATE / size / hz)


def quiet(mono, drop):
    """Seconds until the 50 ms RMS level stays this far below its maximum."""
    level = np.sqrt(np.convolve(mono**2, np.ones(2400) / 2400, "same"))
    return np.flatnonzero(level > level.max() * 10 ** (-drop / 20))[-1] / RATE


def partials(mono):
    start = int(np.argmax(np.abs(mono) > 0.02 * np.abs(mono).max()))
    part = mono[max(0, start - 240):start + int(0.12 * RATE)]
    size = 1 << 18
    power = np.abs(np.fft.rfft(part * np.hanning(len(part)), size))
    level = np.array([20 * np.log10(power[int((220 * k - 25) * size / RATE):int((220 * k + 25) * size / RATE)].max())
                      for k in range(1, 10)])
    return level - level.max()


def write(path, head, rows):
    with path.open("w", newline="") as f:
        csv.writer(f, lineterminator="\n").writerows([head, *rows])


def main():
    program, out = Path(sys.argv[1]).resolve(), Path(sys.argv[2])
    rows = []
    for n, key in enumerate(STRINGS, 1):
        x, digest = render(program, out, f"string{n}", f"0 on {key} 90\n8 end\n", "--room", "0")
        mono, hz = x.mean(1), 440 * 2 ** ((key - 69) / 12)
        rows.append([n, key, f"{hz:.2f}", f"{pitch(mono, hz):.1f}", f"{quiet(mono, 40):.2f}",
                     f"{quiet(mono, 60):.2f}", f"{np.abs(x).max():.4f}", digest])
    write(out / "strings.csv", ["string", "midi", "hz", "cents", "seconds_to_-40dB", "seconds_to_-60dB", "peak",
                                "sha256"], rows)
    level = partials(render(program, out, "a3", "0 on 57 90\n5 end\n", "--room", "0")[0].mean(1))
    gap = level - np.array(REAL)
    gap -= np.median(gap)
    write(out / "partials.csv", ["partial", "real_dB", "model_dB", "difference_dB"],
          [[k + 1, REAL[k], f"{level[k]:.1f}", f"{gap[k]:.1f}"] for k in range(9)])
    x, digest = render(program, out, "passage", "")
    write(out / "passage.csv", ["seconds", "peak", "channel_correlation", "sha256"],
          [[f"{len(x) / RATE:.2f}", f"{np.abs(x).max():.4f}", f"{np.corrcoef(x.T)[0, 1]:.2f}", digest]])
    table = subprocess.run([program, "press"], check=True, capture_output=True, text=True).stdout.splitlines()
    split = next(i for i, line in enumerate(table) if line.startswith("KTO")) - 1
    write(out / "force.csv", ["cents", "right_mm", "friction", "depth_mm", "force_N"],
          [line.split(",") for line in table[1:split]])
    write(out / "friction.csv", ["case", "press_mm", "friction", "highest_cents", "cents_after", "slip_mm"],
          [line.split(",") for line in table[split + 1:]])
    print("mean partial difference", f"{np.abs(gap).mean():.1f} dB")


main()
