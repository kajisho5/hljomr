"""Local VST3 probe. Use an installed copy and an empty private output directory."""

import os
from pathlib import Path
import sys, json, hashlib, mido
import numpy as np

w = Path(os.environ["GRAND_DATA"]).resolve() / "ref"

o = w
o.mkdir(parents=True, exist_ok=True)
piano = Path(os.environ["PIANOTEQ_VST3"]).resolve()
fs, block = 48000, 64
FX = (6, 172, 181, 190, 199, 209)


def taps(t, key=68, v=76, d=3.5, off=64):
    return [(t, (144, key, v)), (t + d, (128, key, off))]


def snapshot(p):
    return [
        (a["index"], a["name"], a["currentValText"], p.get_parameter(a["index"]))
        for a in p.get_parameters_description()
    ]


def digest(x):
    return hashlib.sha256(json.dumps(x, ensure_ascii=False).encode("utf8")).hexdigest()


def play(n, events, duration, tag):
    z = sorted([(round(t * fs), e) for t, e in events], key=lambda v: v[0])
    frames = round(duration * fs)
    if n == "Pt":
        import dawdreamer as daw

        h = daw.RenderEngine(fs, block)
        p = h.make_plugin_processor("p", str(piano))
        before = snapshot(p)
        for j in FX:
            assert "Switch" in before[j][1]
            p.set_parameter(j, 0.0)
        f = mido.MidiFile(type=0, ticks_per_beat=fs // 2)
        tr = f.add_track()
        pt = 0
        for t, e in z:
            m = mido.Message.from_bytes(e)
            m.time = t - pt
            pt = t
            tr.append(m)
        path = w / (tag + ".mid")
        f.save(path)
        assert p.load_midi(str(path), all_events=True)
        h.load_graph([(p, [])])
        h.render(duration + 3 * block / fs)
        lat = p.get_latency_samples()
        x = h.get_audio().T[lat : lat + frames].copy()
        after = snapshot(p)
        assert all(after[j][2] == "Off" and after[j][3] == 0 for j in FX)
        cfg = {
            "schema": ["index", "name", "display", "normalized"],
            "before": before,
            "after": after,
        }
    else:
        raise ValueError(n)
    assert (
        x.shape == (frames, 2)
        and np.isfinite(x).all()
        and (tag.endswith("Empty") or abs(x).max() > 1e-6)
        and 0 <= lat <= 3 * block
    )
    stamp = digest(cfg)
    return x.astype("<f4", copy=False), lat, stamp
