"""Complex projection of modal and microphone paths on one common time base."""

import csv
import sys
from concurrent.futures import ThreadPoolExecutor

import grid
import numpy as np

cases = [[86], [84], [87], [86, 90, 93], [86, 79, 83], [86, 74, 81]]


def db(x):
    return 20 * np.log10(np.maximum(abs(x), 1e-30))


def angle(x, y):
    return np.angle(x * np.conj(y), deg=True)


def case(job):
    i, keys, v = job
    k = keys[0]
    raw = grid.takes([[model, None, keys, v, None]], True)[0]
    total, strings, board = np.split(raw[:, 6:], 3, axis=1)
    other = total - strings - board
    # Observe all paths through the same time-invariant microphone graph.
    mix, s, b, o = grid.pickup(np.stack([total, strings, board, other]))[
        :, :, 1
    ].astype(float)
    null = db(np.linalg.norm(mix - s - b - o) / np.linalg.norm(mix))
    f0 = 440 * 2 ** ((k - 69) / 12)
    start = round(48 * grid.inspect(mix, 48000, k)[9])
    rows = []
    for n in (1, 2):
        a, c = raw[:, 2 * n - 2 : 2 * n].T
        signals = np.stack([a, c, raw[:, 4], raw[:, 5], board[:, 2], s, b, o, mix])
        # Lock analysis frequency to the string pair during the first window.
        z = abs(
            np.fft.rfft(
                signals[:2, start + 960 : start + 8640] * np.hanning(7680), 48000
            )
        ).sum(0)
        lo, hi = round(n * f0 * 0.98), round(n * f0 * 1.04)
        hz = lo + z[lo:hi].argmax()
        kernel = np.exp(-2j * np.pi * hz * np.arange(7680) / 48000) * np.hanning(7680)
        for t in [20, 100, 200, 320, 440, 680, 880]:
            j = start + t * 48
            vec = signals[:, j : j + 7680] @ kernel
            if t == 20:
                base = np.abs(vec)
            l, r, force, velocity, panel, left, right, rest, x = vec

            def cancellation(*q):
                return db(abs(sum(q)) / max(sum(map(abs, q)), 1e-30))

            result = [
                angle(r, l),
                angle(force, l + r),
                angle(velocity, force),
                angle(panel, force),
                angle(right, left),
                angle(x, panel),
                cancellation(l, r),
                cancellation(left, right, rest),
                null,
                *db(vec / base),
            ]
            assert np.isfinite(result).all()
            rows.append(
                [i, model, "+".join(map(str, keys)), v, n, t, hz, *np.round(result, 5)]
            )
    return rows


if __name__ == "__main__":
    grid.wasm, grid.mic, model = sys.argv[1:]
    model = int(model)
    w = csv.writer(sys.stdout, lineterminator="\n")
    w.writerow(
        [
            "id",
            "model",
            "keys",
            "v",
            "partial",
            "ms",
            "Hz",
            "pair_deg",
            "force_pair_deg",
            "motion_force_deg",
            "panel_force_deg",
            "board_strings_deg",
            "mix_panel_deg",
            "pair_sum_db",
            "mic_sum_db",
            "null_db",
            "a_db",
            "b_db",
            "force_db",
            "motion_db",
            "panel_db",
            "strings_mic_db",
            "board_mic_db",
            "other_mic_db",
            "mix_db",
        ]
    )
    with ThreadPoolExecutor(3) as pool:
        for rows in pool.map(
            case,
            [
                (1201 + 3 * i + j, k, v)
                for i, k in enumerate(cases)
                for j, v in enumerate([38, 76, 115])
            ],
        ):
            w.writerows(rows)
            sys.stdout.flush()
