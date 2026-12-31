# A koto calculated from its dimensions

**HLJOMR · Defensive publication I-082 · 1 January 2027 JST**

[Engine](../../../instruments/koto/keisan-koto/engine/) · [Strings](strings.csv) · [Partials](partials.csv) · [Pressing force](force.csv) · [Friction](friction.csv) · [Passage](passage.csv) · [Manifest](../I-082.sha256) · [Verify the evidence](../#verify-the-publication-history)

The koto of [I-077](../I-077/) is a settings file for an engine shared by many instruments. This study builds a separate koto from the length, tension and weight of its strings, the bridges and a wooden body. No recordings are used.

This is an experiment. The default koto, the plugins and the web page still use I-077.

## Try it

Run this from the repository root with Rust, Python 3 and NumPy. Start with your speakers turned down.

```sh
set -eo pipefail
out=$(mktemp -d)
koto=instruments/koto/keisan-koto/engine
cargo build --release --locked --offline --manifest-path $koto/Cargo.toml
python3 docs/disclosure/I-082/measure.py $koto/target/release/render "$out"
for name in strings partials force friction passage; do
  cmp "$out/$name.csv" docs/disclosure/I-082/$name.csv
done
echo "Listen to $out/passage.wav"
```

[passage.txt](passage.txt) is the traditional melody Sakura Sakura. We used Linux on x86-64 with Rust 1.100.1. Another processor can round differently, so the comparison may report small changes.

## How the sound is made

A koto string crosses a movable bridge, the ji. The right side is plucked. The left side can be pressed to raise the pitch.

### Strings

[string.rs](../../../instruments/koto/keisan-koto/engine/src/string.rs) advances up to 96 modes for the right side of a plucked string and up to 24 for the left. The right side moves in two directions, across and along the soundboard, slightly detuned from each other. All 13 strings use 150 N, 1.084 g/m and a total length of 1.499 m. The bridge position sets the pitch.

Three losses are calculated for each mode: drag in air, friction inside the string and energy given to the body at that bridge position. The mean square slope of the moving string raises its tension, which bends the pitch and pushes the bridge.

### Plectrum

The plectrum displaces the string 28 mm from the fixed end, then lets it slip away in 0.04 to 0.13 ms. A harder pluck displaces the string further and releases it faster. In normal koto technique the plectrum comes to rest against the next string. A burst of filtered noise, scaled by the release force and fading with a time constant of 8 ms, represents that stop.

### Body

[body.rs](../../../instruments/koto/keisan-koto/engine/src/body.rs) receives force from every bridge and returns its velocity. It has 22 listed resonances from 84 to 510 Hz and a statistical set above them, thinned out at high frequencies with the average mobility preserved. The bridge weighs 12 g. Radiation is weak below 1.3 kHz.

The body moves the left sides of the strings and the 13 open strings. This link runs one way. Its effect on the plucked string is included as a loss, so the calculation has no feedback loop that could grow.

### Direct sound

The sum of body modes alone took about 48 ms to reach its peak, too slow for a pluck. We added the bridge velocity above 1.3 kHz straight to the output. It stands for the small area of wood under the bridge, which moves before the rest of the board.

### Pressing

[press.rs](../../../instruments/koto/keisan-koto/engine/src/press.rs) finds the tension on both sides of the ji when the left side is pressed 160 mm from it. The string slides over the ji until the tension ratio is no larger than friction allows. The same function gives the depth and the finger force for a wanted pitch.

The playing engine does not use this result yet. It takes a pitch bend from −2 to 4 semitones, applies it to the string plucked last and damps the left side of that string.

## Where the values come from

| Value | Source |
| --- | --- |
| Lengths, diameter, density and stiffness of the string | [Nishiguchi, Ando and Kochi, 2021](https://doi.org/10.20697/jasj.77.10_634), read in full |
| 84 Hz air resonance and 99 Hz top plate | Coaldrake, *Measurement and modelling of the Japanese koto*, ICA 2019, read in full |
| Sixteen resonances from 128 to 475 Hz | Simulated values in a [COMSOL poster](https://www.comsol.com/paper/download/159347/coaldrake_poster.pdf) by the same author |
| 405, 451 and 510 Hz | A search excerpt describing a 2020 article by the same author. We could not open the article |
| 490 Hz | None. We added it to fill a gap |
| Plectrum shape, stop noise, direct sound, body losses, string friction and radiation curve | Design values, tuned by comparison |
| Position of each body mode along the instrument | Unknown. We tried 60 fixed random layouts and kept the one closest to the partials below |

## What was measured

| Check | Result |
| --- | --- |
| Tuning of the 13 open strings | Within 1.1 cents |
| Time to fall by 60 dB | 4.84 s for the lowest string, 2.25 s for the highest |
| Finger force for a semitone | 33.6 N calculated without friction, 31.9 ± 0.70 N in the 2021 article |
| Finger force for a whole tone | 58.9 N calculated without friction, 58.3 ± 1.11 N in the 2021 article |
| Published fixed finger model, silk string | 37.5 and 65.8 N reproduced within 2% |
| First nine partials of 220 Hz against a real koto | 2.6 dB mean difference, up to 8.8 dB for one partial |
| Peak of the passage | 0.299 of full scale |
| Engine tests | 11 passed |

The real partials were read by eye from figure 7 of Coaldrake, *Finite element modelling of Japanese koto strings*, ISMA 2019, with an uncertainty of about 2 dB. The body layout and radiation were chosen with that figure. The agreement is a fit, not an independent test.

Friction at the ji increases the calculated force. With a friction value of 0.12 the semitone needs 51.6 N, far above the measurement. In [friction.csv](friction.csv), pressing 5 or 10 mm with that friction does not move the string over the ji, so the pitch of the right side does not change.

## What listening showed

The repository owner compared versions of the same passage at equal loudness, knowing which was which.

| Version | Comment | Classifier score for Zither | For Electronic tuner |
| --- | --- | --- | --- |
| I-077 koto | Starting point | 0.28 | 0.10 |
| First version of this model | Fairly good, but sounded electronic | 0.03 | 0.36 |
| With direct sound and plectrum stop | The electronic quality was gone | 0.23 | 0.12 |
| This version, with the four corrections below | Not yet compared | 0.24 | 0.11 |

We located the problem by exchanging parts of the sound. Replacing only the first 0.05 s of the first version with the I-077 sound raised the Zither score from 0.03 to 0.40. The onset was at fault and the decay was not.

The classifier is the [AST model](https://huggingface.co/MIT/ast-finetuned-audioset-10-10-0.4593) of I-077. We used it to choose the new values, so its score is not independent evidence. It still scores the simpler I-077 koto higher.

## What failed along the way

- A review before publication found four faults. A bend of about 12 semitones made the output grow without limit. A bend moved every ringing string instead of the pressed one. The left side of a ringing string stopped responding to the others after about a second. Plucking a string that rang in sympathy cut that ringing off in one sample. Each has a test that failed on the old code. The corrected passage differs from the one the owner heard mainly where notes are bent while others ring.
- The first version had a smaller partial difference of 1.9 dB. Fixing the onset increased it to 2.6 dB.
- The direct sound is equal in both channels. The correlation between left and right rose from 0.74 to 0.97, so the koto now sounds narrower.
- Noise while the plectrum presses the string was tried and removed.
- Random numbers first advanced until a string became silent, so one note could change the next. They now advance only while the plectrum sounds.

## What remains uncertain

- One person listened. Nobody compared it with a real koto in a blind test.
- The decay may be shorter than that of a real koto. We found no measured decay times.
- All strings share one thickness and tension. The left hand, tremolo, scraping and vibrato techniques are not modelled.
- It needs about four times the calculation of the I-077 koto. It has no plugin, browser build or test on Windows or macOS.

## Prior work

Modal strings, sympathetic strings, tension modulation and statistical bodies are established methods. The 2021 article presents the pressing model reproduced here. The [I-074 design](../../../instruments/koto/DESIGN.en.md) proposed slip memory at the ji, and [I-074](../I-074/prior-art.md) and [I-078](../I-078/prior-art-jp.md) compare patents by mechanism. No new patent search was performed for this study.

We publish this combination, its code and its limits. We make no claim of novelty, patentability or freedom to operate.

## Rights and rollback

The code is covered by the repository's [Apache License 2.0](../../../LICENSE). It uses the convolution and room of the [I-076 engine](../../../instruments/piano/keisan-grand/) and has no other dependencies. Audio files and the cited articles are not included.

This study also updates CITATION.cff to describe the current collection for its next archive. To withdraw the koto, remove `instruments/koto/keisan-koto` and its two steps in the [research workflow](../../../.github/workflows/research.yml) under a new study number.
