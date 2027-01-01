# The calculated koto becomes the playable koto

**HLJOMR · Defensive publication I-083 · 1 January 2027 JST**

[Engine](../../../instruments/koto/keisan-koto/engine/) · [Setting](../../../instruments/koto/keisan.rs) · [Strings](strings.csv) · [Partials](partials.csv) · [Passage](passage.csv) · [Plugin](builds.csv) · [Manifest](../I-083.sha256) · [Verify the evidence](../#verify-the-publication-history)

[I-082](../I-082/) built a koto from the dimensions and weights of its strings, bridges and body, as an experiment. This study corrects six faults, adds stereo width and a moving pressing hand, and makes it the koto of the plugin and the web page. No recordings are used.

## Try it

Run this from the repository root with Rust, Python 3 and NumPy. Start with your speakers turned down.

```sh
set -eo pipefail
out=$(mktemp -d)
koto=instruments/koto/keisan-koto/engine
cargo build --release --locked --offline --manifest-path $koto/Cargo.toml
python3 docs/disclosure/I-082/measure.py $koto/target/release/render "$out"
for name in strings partials passage; do
  cmp "$out/$name.csv" docs/disclosure/I-083/$name.csv
done
echo "Listen to $out/passage.wav"
```

The script and the passage are those of I-082. Its pressing force and friction tables are unchanged. We used Linux on x86-64 with Rust 1.100.1. Another processor can round differently.

To hear it through the shared engine, as the plugin does, run `python3 agent/skills/physical-modeling/scripts/hljomr.py play koto koto.wav --notes "62 67 69"`.

## What changed in the sound

### Stereo width

In I-082 the direct sound was equal in both channels. Each string now has its own balance, set by the position of its bridge, with the middle of the 13 strings in front.

Twelve delayed copies of the direct sound, spread over 4 ms with random signs and falling in level, stand for wood that moves later and further away. They are added to one channel and subtracted from the other, so the sum of the channels does not change. That keeps the partials measured in mono.

A first attempt used separate delays for each channel. They interfered when the channels were summed, and the partial difference rose to 3.6 dB, above the limit of the test. We kept the limit and changed the method.

### Pressing hand

I-082 moved the pitch directly. The engine now prepares, for every string, a table from pressing depth to pitch using the tension calculation in [press.rs](../../../instruments/koto/keisan-koto/engine/src/press.rs). A pitch bend asks for a depth, and the hand travels there smoothly in about 12 ms. Half the depth gives about a third or less of the pitch. The table uses no friction at the ji. Pulling the string to lower the pitch is still a plain design value.

### Six corrections

A second review, after I-082 was published, found these. Each has a test that failed on the old code.

| Fault in I-082 | Correction |
| --- | --- |
| The output jumped when a string was plucked while others rang | The direct sound of a string opens over 4 ms |
| The output jumped when a string fell silent | It closes over 20 ms |
| The left side of a string received a false impulse at the pluck | The bridge velocity is read once before it is used |
| The left side stopped in one sample | It is damped while the direct sound closes |
| High partials died faster during a bend | The rotation uses a fourth-order approximation |
| A fast second pluck returned the plectrum force to zero | The new pluck starts from the current force |

## How it joins the other instruments

[set.rs](../../../shared/keisan/src/set.rs) has a fourth kind of sound, `Koto`, beside plucked, struck and sustained ones. [play.rs](../../../shared/keisan/src/play.rs) passes notes, bend, ring and room to the koto engine. The plugin generator, windows, browser build, agent skill and shared tests then work as they do for the other instruments.

This needed three additions to the koto. Ring scales the loss of every string mode. A stop message damps the strings in about 20 ms and the body in 0.3 s. Reset returns to exactly the first state. A note off does nothing, because a koto has no dampers.

A review of this connection found two faults, each now covered by a test that failed before. A note played straight after a pitch bend started at the old pitch. A note played straight after a stop message let the sympathetic strings keep ringing. The passage is unchanged by both corrections.

The engine also computes eight modes at a time in the body and the strings. The output did not change by a single bit. On one shared server core the calculation of a 31-second passage fell from about 20% to 11% of real time. In the browser build it takes about 19%, against 10% for a crash cymbal. These are single runs, not a benchmark.

## What was measured

| Check | I-082 | This study |
| --- | --- | --- |
| Tuning of the 13 open strings | Within 1.1 cents | Within 1.1 cents |
| First nine partials of 220 Hz against a real koto | 2.6 dB mean difference | 2.5 dB, up to 8.8 dB for one partial |
| Correlation between left and right | 0.97 | 0.58 |
| Classifier score for Zither | 0.24 | 0.21 |
| Classifier score for Electronic tuner | 0.11 | 0.11 |

The partials, the classifier and their limits are described in I-082. The correlation of the I-077 koto was 0.74 in passage.txt of I-082 and 0.51 in a longer passage used for listening. The classifier was run on the longer passage.

| Check | Result |
| --- | --- |
| Koto engine tests | 21 passed |
| Shared tests over 99 instruments | 17 passed |
| VOLUND checks of the plugin | 12 passed, 0 failed, 11 not run |
| Peak in a second host | 0.2494, the same after a reset |
| Web page in Chromium | Plays on a desktop screen and on a screen the size of an iPhone 15 |

[builds.csv](builds.csv) replaces the koto row of [I-079](../I-079/builds.csv). The [Windows and macOS check](../../../.github/check-keisan.py) compares the koto with the new row, because its sound was replaced on purpose. The other 99 rows are unchanged.

The repository owner listened to this version, knowing which it was, and chose it for the plugin and the web page.

## What remains uncertain

- One person listened. Nobody compared it with a real koto in a blind test.
- The width is a design value. We found no stereo measurement of a koto.
- It is about 2 LU quieter than the I-077 koto in the same passage, which keeps its plucks below the limiter.
- Striking all 51 keys at once takes about half of a server core. A slow phone may drop out earlier.
- Real iPhones, Safari and Firefox were not tested. The earlier uncertainties of I-082 about decay, string thickness and playing techniques remain.

## Prior work

The methods and their sources are listed in I-082. Inverting a decorrelated copy between channels so that the mono sum is preserved is a known way to widen a sound. No new patent search was performed for this study.

We publish this combination, its code and its limits. We make no claim of novelty, patentability or freedom to operate.

## Rights and rollback

The code is covered by the repository's [Apache License 2.0](../../../LICENSE). Audio files are not included.

To return to the I-077 koto, restore `instruments/koto/keisan.rs` from commit `923c2a6` and remove the koto row from the check, under a new study number.
