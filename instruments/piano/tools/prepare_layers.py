"""Pack the optional 24 kHz audition data from four --layer or --full-layer captures.

This is an offline conversion, never part of the plugin. It requires SciPy.
The first 100 ms after trimming define the matched-level listening reference.
"""
from pathlib import Path
import argparse
import json
import numpy as np
from scipy.signal import resample_poly
from check_velocity import VELOCITIES, spectrum

ROOT = Path("results")
LENGTH = 57120
ATTACK = 2400
START = 432
SEARCH = 56


def read(key, velocity, prefix):
    a = np.fromfile(ROOT / f"{prefix}-{key}-{velocity}.f32", "<f4")
    assert len(a) == 115200 and np.isfinite(a).all() and 0 < abs(a).max() < .95
    assert not np.any(a[:576])
    return a.astype(float)


def align(a):
    # Align the adjacent attacks before blending. Anchor the two inner
    # velocities first. Leave enough lead-in to retain the hammer transient.
    offsets = [START] * 4
    for i, ref in ((1, 2), (0, 1), (3, 2)):
        target = a[ref][offsets[ref]:offsets[ref]+4800]
        search = a[i][START-SEARCH:START+4800+SEARCH]
        offsets[i] += int(np.argmax(np.correlate(search, target, mode="valid"))) - SEARCH
    b = np.stack([x[j:j+2*LENGTH] for x, j in zip(a, offsets)])
    b = resample_poly(b, 1, 2, axis=1)
    b[:, -2400:] *= np.linspace(1., 0., 2400)
    return b


def pack_key(key, prefix):
    a = align([read(key, v, prefix) for v in VELOCITIES])
    # Store each take near full scale for quantization, keeping the original
    # attack RMS separately. Playback uses it to restore relative dynamics.
    gain = .96 / np.max(abs(a), axis=1)
    data = np.rint(a * gain[:, None] * 32767).astype("<i2")
    head = data[:, :ATTACK].astype(float)
    rms = np.sqrt(np.mean(head**2, axis=1))
    normalized = head / rms[:, None]
    corr = np.mean(normalized[1:] * normalized[:-1], axis=1)
    assert np.all(corr > -.5) and np.isfinite(normalized).all(), key
    # Verify the actual downsampled, quantized takes at equal attack level.
    # The 24 kHz playback band and onset alignment differ from the host test.
    raw = np.sqrt(np.mean(a[:, :ATTACK]**2, axis=1))
    assert np.all(np.diff(raw) > 0), key
    soft = spectrum(key, normalized[0], 24000)
    hard = spectrum(key, normalized[-1], 24000)
    assert hard[0] > soft[0], (key, soft, hard)
    # Keep the original C2-C6 criterion. At the extended ends the band
    # boundary can sit below the first panel mode or near the Nyquist limit.
    if 36 <= key <= 84:
        assert hard[1] > soft[1], (key, soft, hard)
    elif hard[1] <= soft[1]:
        print(f"MIDI {key}: upper band change {hard[1] - soft[1]:+.2f} dB")
    info = dict(raw=raw.tolist(), rms=rms.tolist(), corr=corr.tolist())
    return data, info


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--full", action="store_true", help="pack 88 keys from --full-layer captures")
    if parser.parse_args().full:
        prefix, first, size, groups, name, variable = "full", 21, 8, 11, "register", "REGISTER"
    else:
        prefix, first, size, groups, name, variable = "layer", 36, 7, 7, "dynamics", "DYNAMICS"
    dest = ROOT / name
    dest.mkdir(exist_ok=True)
    meta = []
    for group in range(groups):
        start = first + size * group
        keys = range(start, start + size)
        chunk = []
        for key in keys:
            data, info = pack_key(key, prefix)
            meta.append(info)
            chunk.append(data)
        block = np.stack(chunk)
        for i, v in enumerate(VELOCITIES):
            block[:, i].tofile(dest / f"{group}-{v}.bin")
    config = dict(velocities=VELOCITIES, length=LENGTH, keys=meta)
    if prefix == "full":
        config.update(first=first, size=size)
    (dest / "index.js").write_text(f"const {variable} = " + json.dumps(config, allow_nan=False) + ";\n")
    print(f"{len(meta)} keys, {len(VELOCITIES)} velocities, {LENGTH} frames per note")


if __name__ == "__main__":
    main()
