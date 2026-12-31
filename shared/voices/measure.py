"""Read the labelled f32le probe, validate every note and print a new CSV."""
import csv
import hashlib
import re
import sys
from pathlib import Path

import numpy as np

ROOT = Path(__file__).resolve().parents[2]
CONDITIONS = [(48000, .72), (48000, .36), (44100, 1.), (96000, .72)]
COLUMNS = "slug code model midi rate touch peak rms_dbfs offset tail_dbfs centroid_hz fundamental_cents pcm_sha256"


def db(x):
    return 10 * np.log10(max(1e-18, np.mean(x*x)))


def measure(x, rate, midi, family):
    note = x[:rate]
    peak, level = abs(x).max(), db(note)
    offset = abs(note.mean())
    tail = db(x[-rate//5:])
    spectrum = abs(np.fft.rfft(note)) ** 2
    centroid = (spectrum * np.arange(len(spectrum))).sum() / spectrum.sum()
    cents = ""
    if family in {"bow", "pluck", "jet", "lip", "single-reed", "double-reed",
                  "free-reed", "cylindrical-reed"}:
        hz = 440 * 2 ** ((midi-69)/12)
        y = note[int(.16*rate):int(.91*rate)]
        n = 131072
        power = abs(np.fft.rfft(y * np.hanning(y.size), n))**2
        lo, hi = int(hz*.92*n/rate), int(hz*1.08*n/rate)
        j = lo + np.argmax(power[lo:hi])
        a, b, c = np.log(power[j-1:j+2]+1e-30)
        if b <= max(a, c) or power[j] < 1e-6 * power.max():
            raise ValueError("no resolved local fundamental")
        f = (j + .5*(a-c)/(a-2*b+c))*rate/n
        cents = f"{1200*np.log2(f/hz):.3f}"
        if abs(float(cents)) >= 6:
            raise ValueError(f"outside 6 cents: {cents}")
    if not (np.isfinite(x).all() and .001 < peak < 1 and level > -60
            and offset < .005 and tail < level and np.isfinite(centroid)):
        raise ValueError(f"bad level/offset/release {peak=} {level=} {offset=} {tail=}")
    return [f"{v:.6f}" for v in (peak, level, offset, tail, centroid)] + [cents]


def main(stream):
    index = (ROOT / "instruments/README.md").read_text(encoding="utf8")
    codes = dict(re.findall(r"\]\(([\w-]+)/DESIGN.md\) \| ([A-Z]{3}) \|", index))
    if len(codes) != 98 or len(set(codes.values())) != 98:
        raise ValueError("check the 98 catalog IDs")
    out = csv.writer(sys.stdout, lineterminator="\n")
    out.writerow(COLUMNS.split())
    reference = []
    for slug, code in sorted(codes.items()):
        pair = []
        for r, t in CONDITIONS:
            key = (slug, code, r, t)
            fields = stream.readline().decode("ascii").split()
            name, ident, family, midi, rate, touch = fields
            if (name, ident, int(rate), float(touch)) != key:
                raise ValueError(f"missing or reordered {key}")
            raw = stream.read(r*8)
            if len(raw) != r*8:
                raise ValueError(f"truncated {key}")
            x = np.frombuffer(raw, "<f4").astype(float)
            try:
                metrics = measure(x, r, int(midi), family)
            except ValueError as error:
                raise ValueError(f"{key}: {error}") from error
            out.writerow(fields + metrics + [hashlib.sha256(raw).hexdigest()])
            if r == 48000:
                pair.append(x / np.linalg.norm(x))
        if abs(pair[0] @ pair[1]) >= .99999:
            raise ValueError(f"touch only changed gain for {slug}")
        reference.append(pair[0])
    if stream.read(1):
        raise ValueError("unexpected trailing data")
    w = np.stack(reference)
    corr = np.abs(w @ w.T)
    np.fill_diagonal(corr, 0)
    if corr.max() >= .99999:
        raise ValueError("duplicate normalized waveform")
    print(f"{len(codes)} instruments, {len(codes)*len(CONDITIONS)} renders, "
          f"max |similarity| {corr.max():.5f}", file=sys.stderr)


if __name__ == "__main__":
    main(sys.stdin.buffer)
