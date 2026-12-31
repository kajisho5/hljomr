# Ninety-nine instruments calculated without recordings

**HLJOMR · Defensive publication I-077 · 31 December 2026 JST**

[Engine](../../../shared/keisan/) · [Measurements](instruments.csv) · [Classifier scores](scores.csv) · [Plugin builds](builds.csv) · [Manifest](../I-077.sha256) · [Verify the evidence](../#verify-the-publication-history)

[I-076](../I-076/) calculated a grand piano. This study applies the same rule to the other 99 instruments in the [catalog](../../../instruments/). Every sound comes from equations and fixed pseudo-random numbers. The source contains no recordings and reads none while playing.

One shared engine plays all 99. Each instrument is a short settings file named `keisan.rs` in its own folder. These are playable polyphonic models. The earlier [voices engine](../../../shared/voices/), the [violin engine](../../../instruments/violin/) and their default sounds are unchanged.

## Try it

Run this from the repository root with Rust, Python 3 and NumPy. Start with your speakers turned down. The script writes two WAV files per instrument to the temporary folder and leaves the repository untouched.

```sh
set -eo pipefail
out=$(mktemp -d)
(cd shared/keisan && cargo build --release --locked --offline)
python3 docs/disclosure/I-077/measure.py shared/keisan/target/release/render "$out"
cmp "$out/instruments.csv" docs/disclosure/I-077/instruments.csv
echo "Listen to the files in $out"
```

We used Linux on x86-64, Rust 1.100.1 and NumPy on Python 3. Another processor or toolchain can round differently, so the final comparison may report small changes.

To build plugins, run `python3 shared/keisan/plugins.py`. It writes one VOLUND project per instrument to `plugins/keisan`, which Git ignores. Then run `volund forge` inside a project.

## How the sounds are made

All values are design values placed within the range of published dimensions and examples. They do not describe a particular instrument. k is a partial number and f its frequency in kHz.

### Plucked strings, 19 instruments

[modal.rs](../../../shared/keisan/src/modal.rs) adds decaying partials. Their frequencies follow `k f₀ sqrt((1 + B k²)/(1 + B))` and their losses `a + b f + c f²` per second. The starting strength is `sin(π k p)/k` for a pluck at p, reduced by the width of the finger or plectrum and by the time the string takes to slip away. A second, weaker set decays more slowly and represents motion parallel to the body.

The electric guitar, electric bass and clavinet read each partial at the pickup position. The sitar, biwa and shamisen add a string that touches the bridge. The harp, koto and zither do not stop at once when a key is released.

### Struck bars, skins and plates, 33 instruments

The same bank of partials is used with other frequencies.

- **Bars and tubes** use a list of frequency ratios, strengths and losses.
- **Skins** use the zeros of Bessel functions, lowered by the mass of the surrounding air. The strike position sets each strength. Hard hits raise the pitch briefly.
- **Plates** use many partials whose spacing widens with frequency. High partials grow after the hit, driven by the energy already in the plate.

Contact lasts a short time that depends on force. A new hit damps what is still ringing. The electric piano passes the tine through a magnetic pickup curve. The snare and tambourine add filtered noise that follows the motion.

### Bowed, blown and free-reed sounds, 47 instruments

[cycle.rs](../../../shared/keisan/src/cycle.rs) calculates one period of the wave at eight strengths for every key, then reads these tables with interpolation. The source wave depends on the family.

| Family | Source |
| --- | --- |
| Bow | Sawtooth force with weaker partials near the bow position |
| Conical reed | Pulse whose closed time follows the missing tip of the cone |
| Cylindrical reed | Odd partials, with even ones entering above the tone holes |
| Lips | Airflow pulse that steepens as it travels through the tube |
| Air jet | Saturating flow across an edge, offset from its centre |
| Free reed | Opening area of a tongue swinging through its frame |

Breath and bow noise, slow pitch drift, onset pitch and vibrato are added while playing. This method does not simulate the feedback between player and tube. Overblowing, squeaks and slurred transitions are therefore absent.

### Bodies and rooms

[body.rs](../../../shared/keisan/src/body.rs) builds a stereo response from a few low resonances, a statistical crowd of higher ones and a fixed tone curve. The room and the convolution come from the I-076 engine. The sitar, viola da gamba and zither also have open strings that respond to what is played.

## What was measured

[instruments.csv](instruments.csv) contains a short passage and one held note for each instrument, with a SHA-256 of the 32-bit float samples.

| Check | Result |
| --- | --- |
| Tuning of the 63 instruments with a clear harmonic series and no open strings | Within 6 cents for the note measured |
| Largest passage peak | 0.605 of full scale, below the output guard |
| Engine tests | 17 passed. They cover block size, loud chords at each sample rate, level across rates, tuning, memory use while playing, reset, channels and the faults listed below |
| Plugin builds | 99 CLAP and 99 VST3 files on Linux x86-64. Each is 1,445,936 to 1,446,256 bytes. One set of 99 totals 143,162,768 bytes |
| VOLUND quick checks | 0 failed for all 99. 75 plugins passed 12 checks and 24 passed 11. The remaining 11 or 12 checks were not run because they need a release record, another format or features these plugins do not have |
| Separate host | All 99 VST3 files loaded in pedalboard 0.9.26, played a note and repeated it exactly after a reset |

### What a classifier heard

We ran a public audio classifier, [AST trained on AudioSet](https://huggingface.co/MIT/ast-finetuned-audioset-10-10-0.4593), on the passages. The expected label was fixed for each instrument. Where AudioSet has no label, we accepted a close relative. A shakuhachi counts as a flute and an erhu as a violin, for example. The rank counts competing instrument labels.

| | Earlier voices engine, 98 instruments | This study, 99 instruments |
| --- | --- | --- |
| Mean score of the expected label | 0.095 | 0.242 |
| Ranked first | 25 | 49 |
| Ranked in the first three | 46 | 74 |

The classifier was consulted repeatedly during tuning, so the improvement is not independent evidence. Its score cannot show that a listener would recognise the instrument. No instrument recordings were used as references in this study.

The 25 instruments outside the first three are accordion, banjo, bouzouki, classical guitar, contrabass clarinet, contrabassoon, crash cymbal, handpan, harmonica, harp, lute, mandolin, oud, piccolo trumpet, ride cymbal, sitar, soprano saxophone, steelpan, tabla, tam tam, tambourine, triangle, tubular bells, viola da gamba and zither. Nine instruments that rank below third place also ranked worse than with the earlier engine: accordion, bouzouki, classical guitar, handpan, lute, oud, piccolo trumpet, ride cymbal and triangle.

## What failed along the way

- A review before publication found eight faults. A tail reported to the host was shorter than the longest ringing sound. Rapid hits on a cymbal could build up. A closed hi-hat hit did not stop an open one. Long notes let the open strings fall silent. A cut left some sounds running. A reset did not repeat the same noise. Vibrato could not be added to instruments that start without it. The pitch glide of drums depended on the sample rate. Each is corrected and has a test.
- Seven of those tests were run against the old code and failed there. The test for the reported tail was written together with its correction.
- The orchestral bass drum first failed the VOLUND sound check. Its range ended at MIDI 43 and none of the notes chosen by the check fell inside it. We extended it to 48, the same as the other bass drum. The failed run and the passing run used the same engine.
- The first drum glide test depended on the delay before the sound started. We replaced it with a comparison of the length of single cycles. The old code differs by 10.1% and the limit is 4%.

## What remains uncertain

- **No listening test has been completed.** We do not claim that these instruments sound real.
- No instrument was calibrated against a real one. Level trims and tone curves were tuned rather than derived.
- The classifier hears several plucked strings as a piano or an electric piano. The handpan is the weakest result, at rank 25.
- Playing techniques such as slides, mutes, bow changes, growl, rolls and hand damping are not modelled. All 99 instruments share the same few controls.
- Windows, macOS and digital audio workstations are untested. The plugins have no release and use the standard VOLUND window.

## Prior work

The ingredients are established. They include modal synthesis, circular membrane theory, brass wave steepening and table lookup. The [I-074 review](../I-074/prior-art.md) compares published research and patents by mechanism. No new patent search was performed for this study.

We publish this combination, its code and its limits. We make no claim of novelty, patentability or freedom to operate.

## Rights and rollback

The new code is covered by the repository's [Apache License 2.0](../../../LICENSE). Generated plugin projects use the existing VOLUND copy in [private-core](../../../instruments/piano/private-core/), with its [notices](../../../NOTICE). The engine has no third-party dependencies. Built plugins and audio files are not included.

To remove the experiment, delete `shared/keisan`, the 99 `keisan.rs` files and the `keisan` job in the [research workflow](../../../.github/workflows/research.yml) under a new study number. No other instrument depends on them.
