"""Measure the old plug-in in an isolated host. Requires numpy and pedalboard."""
from pathlib import Path
import csv, sys
import numpy as np
import pedalboard as pb

out = Path(sys.argv[2])
out.mkdir(exist_ok=True, parents=True)
p = pb.load_plugin(str(Path(sys.argv[1]).resolve()))
p.voicing = "Stage"
p.resonance = "Pair"
p.body = "Timber"
fs = 48000

def render(depth, held, key=68, extra=None, chord=False):
    notes = [key] if not chord else [31, 38, 46, 51]
    events = [(0., 176, 64, depth)]
    for k in notes:
        events.extend([(.15, 144, k, 76), (.15 + (2.1 if held else .25), 128, k, 64)])
    if extra:
        events.extend(extra)
    src = [(bytes([a, b, c]), t) for t, a, b, c in sorted(events)]
    return p.process(src, duration=2.5, sample_rate=fs, num_channels=2,
                     buffer_size=480, reset=True).T[7776:].astype(float)

def level(x):
    return 10*np.log10(np.mean(x*x)+1e-30)

def win(x, t):
    a = round(t*fs)
    return x[a:a+5760]

if '--midi-only' not in sys.argv:
    with (out / "direct.csv").open("w", newline="") as f:
        w = csv.writer(f)
        w.writerow("scenario held cc64 rel_s dBFS delta127 mid_dBFS side_dBFS".split())
        for label, key, held, chord, depths in [
            ("G#4", 68, True, False, range(128)), ("G#4", 68, False, False, range(128)),
            ("G3", 55, False, False, range(0,128,8)), ("bass", 31, False, True, range(0,128,8))
        ]:
            ref = render(127, held, key, chord=chord)
            for depth in depths:
                x = render(depth, held, key, chord=chord)
                for t in [.032, .36, .56, .86, 1.36, 1.86]:
                    y = win(x,t)
                    w.writerow([label, int(held), depth, t, level(y), level(y)-level(win(ref,t)),
                                level(y.mean(axis=1)), level((y[:,0]-y[:,1])*.5)])
                if depth in [88, 111, 127]:
                    print(label, held, depth, [round(level(win(x,t))-level(win(ref,t)), 4)
                                               for t in [.032,.56,1.86]], flush=True)

with (out / "midi.csv").open("w", newline="") as f:
    w = csv.writer(f)
    w.writerow("input max_difference_vs_none early_delta late_delta".split())
    x = render(0, False)
    for name, ev in [
        ("CC66", [(.21,176,66,127)]), ("CC67", [(.04,176,67,127)]),
        ("CC64", [(.2,176,64,127)]),
        ("repedal", [(.2,176,64,127),(.5,176,64,0),(.54,176,64,127)]),
        ("hold_param", []), ("soft_param", [])
    ]:
        p.sostenuto = name == 'hold_param'
        p.soft_pedal = 100. if name == 'soft_param' else 0.
        y = render(0, False, extra=ev)
        w.writerow([name, abs(y-x).max(), *[level(win(y,t))-level(win(x,t)) for t in [.032, .56]]])

with (out / "repedal.csv").open("w", newline="") as f:
    w = csv.writer(f)
    w.writerow("scenario repedal_ms rel_s dBFS".split())
    for label, key, chord in [("G3",55,False), ("bass",31,True), ("G#4",68,False)]:
        for ms in [-1,0,20,40,80,160]:
            # 250 ms key release, pedal starts closing after 350 ms of sustain.
            extra = [] if ms == -1 else [(.50,176,64,0)]
            if ms > 0:
                extra.append((.50 + ms/1000,176,64,127))
            x = render(127,False,key,extra,chord)
            for t in [.22,.35,.41,.50,.56,.86,1.36,1.86]:
                w.writerow([label,ms,t,level(win(x,t))])
            f.flush()
