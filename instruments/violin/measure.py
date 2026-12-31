"""Read the labelled probe stream from stdin. Write one CSV row per stroke."""
import csv
import sys

import numpy as np


def measure(x, rate, target):
    steady = x[int(.30 * rate):int(.97 * rate)]
    n = 65536
    power = abs(np.fft.rfft(steady * np.hanning(len(steady)), n)) ** 2
    freq = np.fft.rfftfreq(n, 1 / rate)
    lo, hi = np.searchsorted(freq, [.93 * target, 1.07 * target])
    j = lo + np.argmax(power[lo:hi])
    a, b, c = np.log(power[j-1:j+2] + 1e-30)
    if 2*b <= a+c:
        raise ValueError("No fundamental peak")
    hz = (j + .5 * (a - c) / (a - 2*b + c)) * rate / n
    cents = 1200 * np.log2(hz / target)
    h = np.rint(freq / hz)
    harmonic = power[(h >= 1) & (abs(freq - h * hz) < 10)].sum() / power.sum()
    centroid = (freq * power).sum() / power.sum()
    level = np.mean(steady ** 2)
    tail = np.mean(x[int(1.35*rate):int(1.45*rate)] ** 2)
    attack = x[:int(.2 * rate)]
    bins = np.fft.rfftfreq(32768, 1 / rate)
    energy = abs(np.fft.rfft(attack * np.hanning(len(attack)), 32768)) ** 2
    harmonics = np.rint(bins / target)
    mask = (harmonics >= 1) & (abs(bins - harmonics * target) < 15)
    onset = energy[mask].sum() / energy.sum()
    return (cents, harmonic, centroid, 10*np.log10(level),
            10*np.log10(tail / level), abs(x).max(), onset)


def main(stream):
    output = csv.writer(sys.stdout, lineterminator="\n")
    output.writerow("rate,a4,open_midi,stop,mm,newton,m_s,cents,harmonic,centroid_hz,rms_dbfs,tail_db,peak,attack_harmonic".split(","))
    failed = 0
    seen = set()
    for header in iter(stream.readline, b""):
        fields = header.decode("ascii").split()
        rate, a4, key, stop = map(int, fields[:4])
        raw = stream.read(6 * rate)
        if len(raw) != 6 * rate or len(fields) != 7:
            raise ValueError("Truncated stroke")
        x = np.frombuffer(raw, "<f4").astype(float)
        target = a4 * 2 ** ((key + stop - 69) / 12)
        metrics = measure(x, rate, target)
        cents, ratio, _, rms, tail, peak, _ = metrics
        if not (np.isfinite(metrics).all() and abs(cents) < 6 and ratio > .8
                and rms > -60 and tail < -5 and peak < 1):
            failed += 1
        output.writerow(fields + [f"{v:.5f}" for v in metrics])
        if tuple(fields) in seen:
            raise ValueError("Duplicate stroke")
        seen.add(tuple(fields))
    print(f"{len(seen)} unique strokes, {failed} outside limits", file=sys.stderr)
    if len(seen) != 372 or failed:
        sys.exit(1)


if __name__ == "__main__":
    main(sys.stdin.buffer)
