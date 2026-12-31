"""Re-record synthetic controls locally, retaining no preset data."""

from host import play, taps, w, fs, np, hashlib, json, mido, piano, block
import csv
from sys import argv
from restrike import TRAIN, TEST, START, RELEASE, HITS, read, level


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


config = sha(piano) if piano.is_file() else str(piano)
assert fs == 48000 and block == 64


def capture(tag, k, times, rerun=False):
    events = [(0, (176, 64, 127))]
    for t in times:
        events.extend(taps(t / 1000, k, 76, 0.12, 64))
    events.append((RELEASE / 1000, (176, 64, 0)))
    path = w / f"Pt-{tag}.f32"
    midi = w / f"{tag}.mid"
    meta = path.with_suffix(".json")
    if not path.exists():
        x, lat, cfg = play("Pt", events, 4.0, tag)
        assert lat == 0 and abs(x).max() < 1
        tmp = path.with_suffix(".partial")
        with tmp.open("xb") as f:
            x.tofile(f)
        with meta.open("x") as f:
            json.dump(dict(latency=lat, config=cfg, plugin=config, sha256=sha(tmp)), f)
        tmp.rename(path)
    manifest = json.loads(meta.read_text())
    assert sha(path) == manifest["sha256"] and config == manifest["plugin"]
    cfg_expected = manifest["config"]
    mid = mido.MidiFile(midi)
    assert mid.type == 0 and mid.ticks_per_beat == 24000
    loc = 0
    actual = []
    for m in mid.tracks[0]:
        loc += m.time
        if not m.is_meta:
            actual.append((loc, tuple(m.bytes())))
    assert actual == [(round(t * fs), e) for t, e in events]
    x = read(path)
    row = dict(
        tag=tag,
        peak=abs(x).max(),
        sha256=sha(path),
        midihash=sha(midi),
        config=cfg_expected,
    )
    if rerun:
        y, lat, cfg = play("Pt", events, 4.0, "again-" + tag)
        assert (
            lat == 0
            and cfg == cfg_expected
            and sha(w / f"again-{tag}.mid") == sha(midi)
        )
        row["AA_dB"] = level(x - y, x)
    print(tag, row.get("AA_dB"), "", flush=True)
    return row


if __name__ == "__main__":
    timed = "--timed" in argv
    rows = [] if timed else [capture("Empty", 0, [], True)]
    done = set()
    for k, gap in TRAIN + TEST:
        t = [START + i * gap for i in range(HITS)]
        if timed:
            for ti in t[1:]:
                if (k, ti) not in done:
                    rows.append(capture(f"{k}-T{ti}", k, [ti]))
                done.add((k, ti))
        else:
            if k not in done:
                rows.append(capture(f"{k}-Solo", k, t[:1], True))
            done.add(k)
            rows.append(capture(f"{k}-R{gap}", k, t, True))
    with (w / ("timed.csv" if timed else "qc.csv")).open(
        "w", newline="", encoding="utf-8-sig"
    ) as f:
        out = csv.DictWriter(f, fieldnames=list(rows[0]))
        out.writeheader()
        out.writerows(rows)
