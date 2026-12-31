# Violin

[HLJOMR](../../README.md) · [日本語](README.ja.md) · [Design notes in Japanese](DESIGN.md)

What changes when a player moves the bow closer to the bridge? This experiment lets you hear the same A played in several ways. It simulates one bowed string at a time. No violin recordings or room effects are used.

## Listen

Run this command in `instruments/violin` with Rust 1.85 or later and FFmpeg installed. Start at low volume.

```sh
cargo run --release --locked --offline --example listen | ffplay -nodisp -autoexit -f f32le -ar 48000 -i -
```

| Start | What you hear |
| --- | --- |
| 0:00 | The four open strings, from G to E. The bow lifts after 1.6 seconds on each string. |
| 0:10 | The open A string bowed 18, 35 and 50 mm from the bridge at the same force and speed. |
| 0:17.5 | The same A played by shortening the D string with a finger. |
| 0:20 | The finger moves slightly back and forth to add vibrato. |

## How it works

The bow grips the string, slips and grips it again. Waves travel from the bow in both directions. The returning waves influence the next slip. Three modes on each of the other open strings exchange energy with the bowed string through a [shared bridge](../../shared/bridge/src/lib.rs). A simplified model of the violin body shapes the sound.

In [372 test strokes](../../docs/disclosure/I-059/violin.csv), the median absolute pitch error during the sustained part of each note was 0.49 cents. The largest was 4.53 cents, compared with 5.03 cents in the [first experiment](results.csv). A semitone is 100 cents. The tests use the same settings we explored while adjusting the model. A test on real instruments and a listening study are still needed.

See the [listening example](examples/listen.rs) to change bow speed, force or position. To repeat the measurements, install Python 3 and NumPy and run the following in this directory.

```sh
cargo test --offline --locked
cargo run --release --offline --locked --example probe | python3 measure.py > /tmp/violin.csv
```

This prototype does not yet play two strings at once, change fingering continuously, accept MIDI or run as a plugin.
