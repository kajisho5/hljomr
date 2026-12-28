"""Check check-clap --listen and export both CC120 examples at one gain."""
from pathlib import Path
import argparse
import wave
import numpy as np

parser = argparse.ArgumentParser()
parser.add_argument("--wav", action="store_true", help="also export listening copies")
export = parser.parse_args().wav

root = Path("results")
for name, start in (("solo", 38400), ("duet", 81600)):
    audio = np.fromfile(root / f"{name}.f32", "<f4")
    assert len(audio) == 115200 and np.isfinite(audio).all()
    assert np.any(audio[24137:38400]) and np.any(audio[start:start+143])
    if name == "duet":
        assert np.any(audio[38544:start])
    assert not np.any(audio[start+143:]), name
    print(name, "last nonzero frame", np.flatnonzero(audio)[-1])
    assert np.max(abs(audio)) * 8 < 1
    if not export:
        continue
    with wave.open(str(root / f"{name}.wav"), "wb") as out:
        out.setparams((1, 2, 48000, 0, "NONE", ""))
        out.writeframes(np.rint(audio * (8 * 32767)).astype("<i2").tobytes())
