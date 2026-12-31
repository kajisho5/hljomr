"""EXP-PNO-1863. Independent decomposition via vector norms on stereo samples."""

import csv
from pathlib import Path

import numpy as np
from capture import TEST, TRAIN, dump, load, w


def norm(x):
    return np.linalg.norm(np.ravel(x))


def db(x):
    return 20 * np.log10(x) if x > 0 else -np.inf


def corr(x, y):
    return np.vdot(x, y) / (norm(x) * norm(y))


def check_3(real, two, solo, g, at3=None, offset=0, duration=35):
    start = (150 + 2 * g) * 48
    f = slice((150 + offset) * 48, (150 + offset + duration) * 48)
    t = slice(start + offset * 48, start + (offset + duration) * 48)
    a = two[t]
    b = real[t] - a
    c = real[t]
    prior = norm(a)
    delta = norm(b)
    full = norm(c)
    first = norm(real[f])
    assert min(prior, delta, full, first) > 0
    c3 = (full**2 - prior**2 - delta**2) / (2 * prior * delta)
    cross = 20 * np.log10(full / np.hypot(prior, delta))
    assert abs(c3 - corr(a, b)) < 1e-10
    assert (
        abs(cross - 10 * np.log10(1 + 2 * c3 * prior * delta / (prior**2 + delta**2)))
        < 1e-10
    )
    pre = slice(start - 35 * 48, start - 480)
    phase = slice(start - 35 * 48, start)
    q = {
        "correlation": c3,
        "cross_dB": cross,
        "incrementOverPrev": db(delta / prior),
        "totalOverPrev": db(full / prior),
        "incrementOverFirst": db(delta / first),
        "prevOverFirst": db(prior / first),
        "totalOverFirst": db(full / first),
        "prePrevOverFirst": db(norm(two[phase]) / norm(real[150 * 48 : 185 * 48])),
        "priorNull_dB": db(norm(two[pre] - real[pre]) / norm(two[pre])),
        "prefixMax": np.max(np.abs(real[: start - 480] - two[: start - 480])),
        "prefixAtEventMax": np.max(np.abs(real[:start] - two[:start])),
        "soloPrefixMax": np.max(
            np.abs(real[: (150 + g - 10) * 48] - solo[: (150 + g - 10) * 48])
        ),
    }
    if at3 is not None:
        unit = at3[t]
        q.update(
            unitCorr=corr(unit, b),
            unitPrevCorr=corr(a, unit),
            unitResidual_dB=db(norm(b - unit) / delta),
            unitCross_dB=db(norm(a + unit) / np.hypot(prior, norm(unit))),
            unitLevel_dB=db(delta / norm(unit)),
        )
    return q


def rows(cases, offset=0, duration=35):
    e = load(w / "Pt-Empty.f32")
    for k, g in cases:
        read = lambda tag, k=k: load(w / f"Pt-{k}-{tag}.f32")
        q = check_3(
            read(f"R{g}"),
            read(f"Two{g}"),
            read("Solo"),
            g,
            read(f"T{150 + 2 * g}") - e,
            offset,
            duration,
        )
        yield dict(key=k, name="Pt", gap=g, **q)


def run():
    with (Path(__file__).resolve().parents[2] / "motion_study/tables/Third.csv").open(
        encoding="utf-8-sig"
    ) as f:
        prior = {
            (int(r["key"]), int(r["gap"])): r
            for r in csv.DictReader(f)
            if r["name"] == "Pt"
        }
    assert len(prior) == 4
    for name, cases in [("train", TRAIN), ("test", TEST)]:
        results = list(rows(cases))
        for row in results:
            pair = (row["key"], row["gap"])
            if pair in prior:
                assert all(
                    abs(row[k] - float(v)) < 1e-11
                    for k, v in prior[pair].items()
                    if k != "name"
                )
            print(
                pair,
                *[
                    round(row[k], 3)
                    for k in [
                        "correlation",
                        "cross_dB",
                        "prevOverFirst",
                        "incrementOverFirst",
                        "unitCorr",
                        "unitPrevCorr",
                        "unitResidual_dB",
                    ]
                ],
                row["prefixMax"],
                row["prefixAtEventMax"],
            )
        dump(f"third-{name}.csv", results)
        windows = [
            dict(start_ms=t, stop_ms=t + d, **r)
            for t, d in [(0, 10), (10, 25), (35, 65), (0, 100)]
            for r in rows(cases, t, d)
        ]
        dump(f"windows-{name}.csv", windows)


if __name__ == "__main__":
    run()
