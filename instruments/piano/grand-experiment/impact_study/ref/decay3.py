"""Resolve first/second cross terms in the residual at the nominal third MIDI event."""

import numpy as np
from capture import TEST, TRAIN, dump, load, w
from verify3 import corr, db, norm


def angle(x, y):
    return np.angle(np.vdot(x, y), deg=True)


def tones(k, g, a, b, empty, real):
    c = 48 * (150 + 2 * g)
    first = a - empty
    second = b - a
    residual = b - empty
    third = real - b
    unit = first[c - 48 * g : c - 48 * g + 35 * 48]
    sl = slice(c, c + 35 * 48)
    u, v, s, t = [x[sl] for x in (first, second, residual, third)]
    f = 440 * 2 ** ((k - 69) / 12)
    cross = lambda x, y: db(norm(x + y) / np.hypot(norm(x), norm(y)))
    q = {
        "key": k,
        "gap": g,
        "cross12_dB": cross(u, v),
        "corr12": corr(u, v),
        "e2Over1_dB": db(norm(v) / norm(u)),
        "synthCross12_dB": cross(u, unit),
        "synthPrevDiff_dB": db(norm(s) / norm(u + unit)),
    }
    for h in range(1, 6):
        kernel = np.hanning(len(u)) * np.exp(
            -2j * np.pi * f * h * np.arange(len(u)) / 48000
        )
        U, V, S, T, A = [kernel @ x for x in (u, v, s, t, unit)]
        q.update(
            {
                f"h{h}_{name}": r
                for name, r in {
                    "cross12_dB": cross(U, V),
                    "angle12_deg": angle(U, V),
                    "e2Over1_dB": db(norm(V) / norm(U)),
                    "synthAngle12_deg": angle(U, A),
                    "prevOver3_dB": db(norm(S) / norm(T)),
                    "angle3_deg": angle(S, T),
                }.items()
            }
        )
    return q


if __name__ == "__main__":
    e = load(w / "Pt-Empty.f32")
    for name, cases in [("train", TRAIN), ("test", TEST)]:
        rows = []
        for k, g in cases:
            read = lambda t, k=k: load(w / f"Pt-{k}-{t}.f32")
            q = tones(k, g, read("Solo"), read(f"Two{g}"), e, read(f"R{g}"))
            rows.append(q)
            print(
                k,
                g,
                *[
                    round(q[n], 2)
                    for n in [
                        "cross12_dB",
                        "synthCross12_dB",
                        "synthPrevDiff_dB",
                        "h1_cross12_dB",
                        "h1_angle12_deg",
                        "h1_e2Over1_dB",
                        "h1_synthAngle12_deg",
                        "h2_cross12_dB",
                        "h3_cross12_dB",
                    ]
                ],
            )
        dump(f"residual-{name}.csv", rows)
