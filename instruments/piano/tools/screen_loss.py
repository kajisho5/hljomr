"""EXP31. Cheap loss screening on saved EXP19 takes, never a pass criterion."""
from itertools import product

import numpy as np

from check_coupled import RATE, read
from check_tuning import GRID, TIMES, VELOCITIES, WINDOW, describe, frequency


def power(x):
    frames = np.lib.stride_tricks.sliding_window_view(x * x, len(WINDOW))[::480]
    return np.einsum("ij,j->i", frames, WINDOW) / WINDOW.sum()


def bands(key, v, tick):
    x = read(f"tuning/{key}-{v}-{tick}", 8 * RATE)
    hz = np.fft.rfftfreq(len(x), 1 / RATE)
    base = np.fft.irfft(np.fft.rfft(x) * (abs(hz - frequency(key)) < 25))
    return power(base), power(x - base)


def screen(key, tick):
    # Ignore coupling changes and cross terms in this proxy. The actual
    # experiment simulates the coupled system again for every selected pair.
    pairs = [bands(key, v, tick) for v in VELOCITIES]
    ranked = []
    for low, high in product(range(0, 121, 5), range(0, 201, 10)):
        first = np.exp(-2 * (low / 100) * TIMES)
        upper = np.exp(-2 * (high / 100) * TIMES)
        passes = 0
        for a, b in pairs:
            p = a * first + b * upper
            passes += describe(10 * np.log10(p / p[TIMES <= .30].max()))["meets"]
        if passes:
            ranked.append((-passes, low + high, low, high))
    if ranked:
        negative, _, low, high = min(ranked)
        print(key, tick / 100, -negative, low / 100, high / 100)


if __name__ == "__main__":
    print("key cents matches fundamental_loss upper_loss")
    for note in (60, 84):
        for spread in GRID[note]:
            if spread:
                screen(note, spread)
