import numpy as np
from capture import TEST, TRAIN, dump, load, timed, w
from decay3 import angle
from verify3 import db, norm


def project_gap(k, g, solo, two, empty, second, offset, side):
    f = 440 * 2 ** ((k - 69) / 12)
    c = 48 * (150 + g + offset)
    sl = slice(c, c + 35 * 48)
    kernel = np.hanning(1680) * np.exp(-2j * np.pi * f * np.arange(1680) / 48000)
    u, v, z = [kernel @ x[sl] for x in (solo - empty, two - solo, second - empty)]
    return {
        "key": k,
        "gap": g,
        "start_after_second_ms": offset,
        "condition": side,
        "angle12": angle(u, v),
        "angle12solo": angle(u, z),
        "angle2": angle(z, v),
        "level2_dB": db(norm(v) / norm(z)),
        "h1cross_dB": db(norm(u + v) / np.hypot(norm(u), norm(v))),
        "h1soloCross_dB": db(norm(u + z) / np.hypot(norm(u), norm(z))),
    }


if __name__ == "__main__":
    e = load(w / "Pt-Empty.f32")
    for name, cases in [("train", TRAIN), ("test", TEST)]:
        out = []
        for k, g in cases:
            solo = load(w / f"Pt-{k}-Solo.f32")
            two = load(w / f"Pt-{k}-Two{g}.f32")
            tag = f"{k}-T{150 + g}"
            p = w / f"Pt-{tag}.f32"
            if (k, g) in timed:
                second = load(p)
                side = "grand11 timed"
            else:
                second = e + np.roll(solo - e, g * 48, axis=0)
                side = "sample shift"
            for t in [5, 40, 75, 110, 145, 180, g]:
                out.append(project_gap(k, g, solo, two, e, second, t, side))
            print(k, g, side, *[round(q["angle2"], 1) for q in out[-7:]])
        dump(f"phase12-{name}.csv", out)
