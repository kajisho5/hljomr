"""Optional lossless packaging for the private listening site, after --full.

Run from instruments/piano. Supply the EXP13 register directory and dry probe
directory separately so an earlier model is never replaced by the current one.
"""
import argparse
import base64
import json
from pathlib import Path
import zlib

import numpy as np
from scipy.signal import resample_poly

ROOT = Path("results")


def pack_bank(source, variable):
    # A third difference modulo 2^16 is invertible by three running sums.
    # Separate low and high bytes to improve Deflate compression.
    dest = ROOT / "listening" / variable.lower()
    dest.mkdir(parents=True, exist_ok=True)
    text = (source / "index.js").read_text().split(" = ", 1)[1]
    info = json.loads(text.strip().removesuffix(";"))
    info["codec"] = "delta3"
    count = info["length"] * info["size"]
    for g in range(len(info["keys"]) // info["size"]):
        for v in info["velocities"]:
            name = f"{g}-{v}.bin"
            pcm = np.fromfile(source / name, "<i2")
            assert pcm.size == count
            delta = np.diff(pcm, n=3, prepend=np.zeros(3, dtype="<i2"))
            planes = delta.astype("<i2").view("u1").reshape(-1, 2).T.tobytes()
            packed = zlib.compress(planes, 5)
            restored = np.frombuffer(zlib.decompress(packed), "u1").reshape(2, -1)
            samples = restored.T.copy().view("<i2").ravel()
            for _ in range(3):
                samples = samples.cumsum(dtype="<i2")
            np.testing.assert_array_equal(samples, pcm)
            (dest / name).write_bytes(packed)
    (dest / "index.js").write_text(f"const {variable} = " + json.dumps(info) + ";\n")


def clips(previous):
    out = {}
    for model, source in enumerate([previous, ROOT], start=13):
        for tag, name in [("beat", "beat-69"), ("damped", "damped"), ("open", "octave")]:
            x = np.fromfile(source / (name + ".f32"), "<f4")
            assert len(x) == (216000 if tag == "beat" else 144000)
            audio = resample_poly(x.astype(float), 1, 2) * 6
            audio[-1200:] *= np.linspace(1., 0., 1200)
            assert 0 < np.max(abs(audio)) < .98
            data = np.rint(audio * 32767).astype("<i2")
            out[tag + str(model)] = base64.b64encode(data.tobytes()).decode()
    (ROOT / "listening/coupled.js").write_text("Object.assign(CLIPS," + json.dumps(out) + ");\n")


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("previous_register", type=Path)
    parser.add_argument("previous_probes", type=Path)
    args = parser.parse_args()
    pack_bank(args.previous_register, "REGISTER")
    pack_bank(ROOT / "register", "UNISON")
    clips(args.previous_probes)


if __name__ == "__main__":
    main()
