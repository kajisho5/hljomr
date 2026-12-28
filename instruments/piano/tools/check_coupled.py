"""Detect beat recovery and the unstruck octave in dry keyboard output."""
from pathlib import Path
import numpy as np

RATE = 48000


def read(name, count):
    x = np.fromfile(Path("results") / f"{name}.f32", "<f4").astype(float)
    assert len(x) == count and np.isfinite(x).all() and 0 < abs(x).max() < .95, name
    assert not np.any(x[:576]), name
    return x


def band(x, key, harmonic):
    # Complex demodulation isolates one partial from the broadband decay.
    f = 440 * 2**((key-69)/12) * harmonic
    window = np.hanning(8640)
    kernel = window * np.exp(-2j*np.pi*f*np.arange(len(window))/RATE)
    frames = np.lib.stride_tricks.sliding_window_view(x, len(window))[::480]
    times = (np.arange(len(frames))*480 + len(window)/2) / RATE
    amplitude = 2*np.abs(frames @ kernel)/window.sum()
    assert np.all(amplitude > 0)
    return times, 20*np.log10(amplitude)


def recovery(x, key, harmonic, start, end, later):
    times, levels = band(x, key, harmonic)
    candidates = np.flatnonzero((times >= start) & (times < end))
    trough = candidates[levels[candidates].argmin()]
    rise = levels[(times >= end) & (times <= later)].max() - levels[trough]
    print(f"MIDI {key} partial {harmonic}: min {times[trough]:.2f} s, recovery {rise:+.2f} dB")
    assert start < times[trough] < end - .01 and rise > 2., "missing beat recovery"


def main():
    c, a = (read(f"beat-{k}", 216000) for k in (60, 69))
    recovery(c, 60, 1, 1.2, 1.85, 2.5)
    recovery(c, 60, 2, .72, 1.18, 1.8)
    recovery(a, 69, 1, .66, 1.13, 1.9)
    damped, octave, neighbor = (read(name, 144000) for name in ("damped", "octave", "neighbor"))
    tail = slice(RATE//2, RATE*3//2)

    def level(x):
        power = np.mean(x[tail]**2)
        assert power > 0
        return 10*np.log10(power)

    print("0.5-1.5 s RMS (dBFS), damped / C5 open / C#5 open:",
          [round(float(level(x)), 2) for x in (damped, octave, neighbor)])
    assert level(octave) > max(level(damped), level(neighbor)) + 12
    change = (octave - damped)[tail]
    peak = np.argmax(abs(np.fft.rfft(change * np.hanning(RATE))))
    print(f"Dominant resonance in the difference: {peak} Hz")
    assert 520 <= peak <= 528


if __name__ == "__main__":
    main()
