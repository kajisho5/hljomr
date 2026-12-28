"""Validate the captured plugin output and its fixed-gain mono listening copy."""
from pathlib import Path
import json
import argparse
import wave
import numpy as np

parser = argparse.ArgumentParser()
parser.add_argument("--wav", action="store_true", help="also export listening copies")
export = parser.parse_args().wav

rate, count, gain = 48000, 115200, 8
raw = np.fromfile("results/host.f32", dtype="<f4").reshape(3, count).astype(float)
assert np.isfinite(raw).all()
assert np.all(raw[:, :5773] == raw[0, :5773])
first = [int(np.flatnonzero(row != raw[0])[0]) for row in raw[1:]]
assert all(5773 <= v < 18713 for v in first)
assert np.any(raw[1, 5773:18713] != raw[2, 5773:18713])

def rms_db(values):
    return (10 * np.log10(np.mean(values**2, axis=1))).tolist()

during = rms_db(raw[:, 24000:38400])
tail = rms_db(raw[:, 40800:62400])
late = rms_db(raw[:, 105600:115200])
assert during[0] < during[1] < during[2]
assert tail[0] + 6 < tail[1] < tail[2] - 6
assert late[2] < tail[2] - 35 and max(late) < -95
peak = float(abs(raw).max())
assert peak * gain < 1
peak_pcm = round(peak * gain * 32767)
assert peak_pcm < 32767
if export:
    pcm = np.rint(raw.ravel() * gain * 32767).astype("<i2")
    wav = "results/Pedal.wav"
    with wave.open(wav, "wb") as dest:
        dest.setparams((1, 2, rate, 0, "NONE", "not compressed"))
        dest.writeframes(pcm.tobytes())
    with wave.open(wav, "rb") as src:
        assert src.getparams()[:4] == (1, 2, rate, 3 * count)
        data = np.frombuffer(src.readframes(src.getnframes()), dtype="<i2")
        assert np.array_equal(pcm, data) and not (abs(data) == 32767).any()
info = dict(rate=rate, frames_each=count, depths=[0,64,127], cc64_frame=5773,
            first_diff_from_zero_depth=first, first_release_frame=18713,
            rms_dbfs_050_080=during, rms_dbfs_085_130=tail,
            rms_dbfs_220_240=late, peak=peak, listening_gain=gain,
            listening_seconds=raw.size/rate, listening_peak_dbfs=float(20*np.log10(peak_pcm/32768)))
print(json.dumps(info, indent=2))
Path("results/audio.json").write_text(json.dumps(info, indent=2)+"\n")
