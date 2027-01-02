"""Measure the 41 wind instruments of this study. Needs NumPy.

usage: measure.py            write keys.csv, instruments.csv and tubes.csv next to this file
       measure.py examples OUT  write the partials of the I-077 model, for keisan-wind NAME learn 48 --like OUT/NAME.txt
       measure.py pieces OUT render the I-077 passage of each instrument with the old and the new model

Build first: cargo build --release --locked in shared/keisan and in shared/keisan-wind.
"""
import csv
import importlib.util
import subprocess
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
NEW = ROOT / "shared/keisan-wind/target/release/keisan-wind"
OLD = ROOT / "shared/keisan/target/release/render"
RATE, FORCES = 48_000, (.24, .6, .94)


def instruments():
    lines = subprocess.run([NEW, "list"], check=True, capture_output=True, text=True).stdout.splitlines()
    return [(name, int(low), int(high)) for name, low, high in map(str.split, lines)]


def scan(name, count, folder):
    """Every key at three strengths, one second each, without the room: key, strength, sample."""
    path = folder / f"{name}.f32"
    subprocess.run([NEW, name, "scan", path], check=True)
    x = np.fromfile(path, "<f4").astype(float).reshape(count, 3, RATE)
    path.unlink()
    return x


def pitch(x, hz):
    """Cents from the key in the last 0.6 s. Searches half an octave around the key with the sum of 12 partials."""
    size = 1 << 17
    part = x[int(.4 * RATE):]
    spectrum = np.abs(np.fft.rfft(part * np.hanning(len(part)), size))
    cents = np.arange(-600, 601)
    total = np.zeros(len(cents))
    for n in range(1, 13):
        f = n * hz * 2 ** (cents / 1200)
        if f[-1] < RATE / 2:
            total += np.interp(f * size / RATE, np.arange(len(spectrum)), spectrum)
    return int(cents[total.argmax()])


def partials(x, hz):
    """Level of partials 1 to 12 against the strongest, in dB."""
    size = 1 << 17
    part = x[int(.4 * RATE):]
    spectrum = np.abs(np.fft.rfft(part * np.hanning(len(part)), size))
    out = []
    for n in range(1, 13):
        low, high = (int(n * hz * 2 ** (c / 1200) * size / RATE) for c in (-70, 70))
        out.append(spectrum[low:high + 2].max() if high < size / 2 - 2 else 0)
    return 20 * np.log10(np.array(out) / max(out) + 1e-6)


def below(x, hz):
    """Strongest partial of a tone an octave or a twelfth lower that the key's own partials do not explain, in dB against the strongest partial."""
    size = 1 << 17
    part = x[int(.4 * RATE):]
    spectrum = np.abs(np.fft.rfft(part * np.hanning(len(part)), size))

    def peak(n):
        low, high = (int(n * hz * 2 ** (c / 1200) * size / RATE) for c in (-70, 70))
        return spectrum[low:high + 2].max() if high < size / 2 - 2 else 0
    own = max(peak(n) for n in range(1, 13))
    return 20 * np.log10(max(peak(n) for n in (1 / 2, 3 / 2, 5 / 2, 1 / 3, 2 / 3, 4 / 3, 5 / 3)) / own + 1e-6)


def level(x):
    return 10 * np.log10((x[int(.4 * RATE):] ** 2).mean() + 1e-20)


def centre(x):
    spectrum = np.abs(np.fft.rfft(x[int(.4 * RATE):])) ** 2
    return (spectrum * np.fft.rfftfreq(RATE - int(.4 * RATE), 1 / RATE)).sum() / spectrum.sum()


def one(row, folder):
    name, low, high = row
    x = scan(name, high - low + 1, folder)
    keys = []
    for i in range(len(x)):
        hz = 440 * 2 ** ((low + i - 69) / 12)
        for j, f in enumerate(FORCES):
            p = partials(x[i, j], hz)
            keys.append(dict(instrument=name, key=low + i, force=f, cents=pitch(x[i, j], hz), below_db=f"{below(x[i, j], hz):.0f}",
                             level_db=f"{level(x[i, j]):.2f}",
                             spectral_centre_hz=f"{centre(x[i, j]):.0f}", **{f"partial_{n + 1}_db": f"{v:.0f}" for n, v in enumerate(p)}))
    off = np.array([abs(k["cents"]) for k in keys])
    # A higher resonance: only every second or every third partial is there. A lower one: partials between those of the key
    part = np.array([[float(k[f"partial_{n}_db"]) for n in range(1, 13)] for k in keys])
    gone = np.min([np.delete(part, slice(n - 1, None, n), axis=1).max(axis=1) for n in (2, 3)], axis=0) < -25
    wrong = (off > 100) | gone | (np.array([float(k["below_db"]) for k in keys]) > -25)
    size = np.array([float(k["level_db"]) for k in keys]).reshape(-1, 3)
    bright = np.array([float(k["spectral_centre_hz"]) for k in keys]).reshape(-1, 3)
    return keys, dict(instrument=name, low_key=low, high_key=high, notes=len(keys), within_20_cents=int(((off <= 20) & ~wrong).sum()),
                      on_another_resonance=int(wrong.sum()), soft_to_loud_db=f"{(size[:, 2] - size[:, 0]).mean():.1f}",
                      largest_step_db=f"{np.abs(np.diff(size[:, 1])).max():.1f}",
                      **{f"spectral_centre_{s}_hz": f"{np.exp(np.log(bright[:, j]).mean()):.0f}" for j, s in enumerate(("soft", "medium", "loud"))})


def write(name, rows):
    with (HERE / name).open("w", newline="") as file:
        out = csv.DictWriter(file, rows[0], lineterminator="\n")
        out.writeheader()
        out.writerows(rows)


def pieces(out):
    spec = importlib.util.spec_from_file_location("passages", HERE.parent / "I-077/measure.py")
    passages = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(passages)
    listing = subprocess.run([OLD, "list"], check=True, capture_output=True, text=True).stdout.splitlines()
    bases = {r[0]: [int(x) for x in r[2:5]] for r in (line.split("\t") for line in listing)}
    for version in ("old", "new"):
        (out / version).mkdir(parents=True, exist_ok=True)
    for name, _, _ in instruments():
        notes, end = passages.passage(name, *bases[name])
        lines = [x for t, length, k, v in notes for x in (f"{t + .05:.4f} on {k} {v}", f"{t + .05 + length:.4f} off {k}")]
        script = out / f"{name}.txt"
        script.write_text("\n".join([*lines, f"{end} end"]) + "\n")
        for version, program in (("old", OLD), ("new", NEW)):
            subprocess.run([program, name, script, out / version / f"{name}.wav"], check=True, stdout=subprocess.DEVNULL)


def examples(row, out):
    """Every second key at four strengths: strength, key, partials 1 to 12 against the strongest, energy above 4 and 8 kHz."""
    name, low, high = row
    lines = []
    with tempfile.TemporaryDirectory() as folder:
        script, sound = Path(folder) / "note.txt", Path(folder) / "note.wav"
        for key in range(low, high + 1, 2):
            hz = 440 * 2 ** ((key - 69) / 12)
            for j, force in enumerate((.2, .45, .7, .95)):
                script.write_text(f"0 on {key} {round(force * 127)}\n1.2 off {key}\n1.5 end\n")
                subprocess.run([OLD, name, script, sound, "--room", "0"], check=True, stdout=subprocess.DEVNULL)
                data = sound.read_bytes()
                x = np.frombuffer(data[data.index(b"data") + 8:], "<f4").reshape(-1, 2).mean(1)[int(.4 * RATE):int(1.1 * RATE)]
                size = 1 << 17
                spectrum = np.abs(np.fft.rfft(x * np.hanning(len(x)), size))
                top = [spectrum[int(n * hz * .985 * size / RATE):int(n * hz * 1.015 * size / RATE) + 2].max() if n * hz < 2e4 else 0
                       for n in range(1, 13)]
                power, f = spectrum ** 2, np.arange(len(spectrum)) * RATE / size
                above = [10 * np.log10(power[f > cut].sum() / power.sum() + 1e-9) for cut in (4000, 8000)]
                lines.append(" ".join([str(j), str(key), *(f"{v:.1f}" for v in [*20 * np.log10(np.array(top) / max(top) + 1e-5), *above])]))
    (out / f"{name}.txt").write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    if sys.argv[1:2] == ["pieces"]:
        pieces(Path(sys.argv[2]).resolve())
    elif sys.argv[1:2] == ["examples"]:
        target = Path(sys.argv[2]).resolve()
        target.mkdir(parents=True, exist_ok=True)
        with ThreadPoolExecutor(3) as pool:
            list(pool.map(lambda r: examples(r, target), instruments()))
    else:
        with tempfile.TemporaryDirectory() as folder, ThreadPoolExecutor(3) as pool:
            results = list(pool.map(lambda r: one(r, Path(folder)), instruments()))
        write("tubes.csv", [dict(instrument=n, key=k, key_hz=f"{440 * 2 ** ((k - 69) / 12):.1f}", frequency_hz=hz, input_impedance=z)
                            for n, k in (("clarinet", 50), ("alto-saxophone", 49), ("trumpet", 58))
                            for hz, z in (line.split(",") for line in subprocess.run([NEW, n, "tube", str(k)], check=True,
                                          capture_output=True, text=True).stdout.splitlines()) if float(hz) <= 2500])
        write("keys.csv", [k for keys, _ in results for k in keys])
        write("instruments.csv", [row for _, row in results])
