# Evening out the loudness of neighbouring keys behind a resonant body

**HLJOMR · Defensive publication I-102 · 3 January 2027 (JST)**

[日本語](README.ja.md) · [Program](../../../shared/keisan/) · [Every key](levels.csv) · [Bent keys](bends.csv) · [Manifest](../I-102.sha256) · [Verify the evidence](../#verify-the-publication-history)

The instruments of the website, the plugins and the command line calculate strings, bars, skins, bows and reeds, and send the result through a body: a few hundred resonances of wood, skin or metal with two entries and two exits. Before a key is played, the program predicts how loud it will be and sets its level. This prediction looked at the body in bands of ±9 % in frequency and added the power of the four paths as if they were independent.

They are not. Both entries get the same signal, and at each exit the two paths add up at some pitches and cancel at others. A key whose strong partials fall on a cancellation came out much weaker than its neighbour. On the cello two neighbouring keys differed by up to 9.5 dB, on the viola by 9.0 dB.

The program now works out the sum of the two paths for the position of each key, in bands of ±1 %, and sets the level from that. The largest step between neighbours falls to 3.2 dB on the cello and 1.6 dB on the viola. Of the 84 instruments measured with this program, 26 had a step of 4 dB or more before and 15 have one now. Each key is multiplied by one number. Its waveform does not change apart from that. When the pitch is bent, the number follows the pitch, so that a bent key is as loud as the key it reaches.

**In use.** The website, the plugins and the command line use this version after the merge. Nobody has compared the two versions by ear when this is written.

## How it works

<picture><source media="(prefers-color-scheme: dark)" srcset="figures/body.dark.svg"><img src="figures/body.light.svg" width="470" alt="Why one key could sound weaker than its neighbour. One key has partials of known strength. It enters the body twice, low keys more on the left and high keys more on the right. Each entry has its own response. The two meet at each ear, where they add up at some pitches and cancel at others. The loudness at the ear is now known before the key is played, and evened out."></picture>

| Symbol | Meaning | Unit |
| --- | --- | --- |
| $`f`$ | frequency | Hz |
| $`H_{oe}(f)`$ | complex response of the body from the entry $`e`$ (left L, right R) to the exit $`o`$ (1, 2) | – |
| $`r`$ | share of the signal that goes to the right entry: 0.3 for the lowest key to 0.7 for the highest, 0.5 for bowed and blown instruments | – |
| $`E(f)`$ | sensitivity of the ear: the A curve, 0 dB at 1 kHz, its amplitude raised to the power 0.45 | – |
| $`W(f)`$ | predicted strength at the ear as it was, bands of ±9 % | – |
| $`G_r(f)`$ | predicted strength at the ear now, bands of ±1 % | – |
| $`f_n,\ a_n,\ \sigma_n`$ | frequency, strength and decay of partial $`n`$ | Hz, –, 1/s |
| $`T`$ | time over which the loudness is taken, 0.15 s | s |
| $`g`$ | level of the key | – |
| $`b`$ | bend of the pitch | semitones |
| $`q(b)`$ | further factor while the pitch is bent | – |

**Before.** The powers of the four paths were added:

```math
W(f)=E(f)\sqrt{\Big\langle \tfrac12\sum_{o,e}|H_{oe}|^2\Big\rangle_{f/1.09}^{1.09f}}
```

**Now.** The paths are added first, with their phases:

```math
G_r(f)=E(f)\sqrt{\Big\langle \sum_{o}\big|(1-r)\,H_{oL}+r\,H_{oR}\big|^2\Big\rangle_{f/1.01}^{1.01f}}
```

The mean over ±1 %, 17 cents, keeps a key from depending on the exact centre of one resonance. It is about as far as vibrato and the drift of the pitch move a partial.

**Level of a struck or plucked key.** The partials decay, so the energy of the first 0.15 s counts:

```math
g=\Big[\sum_n \big(a_n\,G_r(f_n)\big)^2\ \frac{1-e^{-2\sigma_nT}}{2\sigma_nT}\Big]^{-1/2}
```

Here $`a_n`$ includes the softness of the hand or hammer. For bowed and blown instruments the partials do not decay and the last factor is 1. Organ stops with several ranks add the energy of the ranks.

**The same number for everything in the key.** The noise of the stroke, the bow or the breath and the snares of a drum had their own levels. They are now multiplied by the same correction, $`\sum(a_nW)^2`$ against $`\sum(a_nG_r)^2`$, so that the balance between tone and noise of a key stays as it was.

**Bending the pitch.** A key whose level was raised because its partials lie on a cancellation would become far too loud once a bend moves them away from it. The level therefore follows the bend $`b`$. With $`L(b)`$ for the square root of the sum above taken at the frequencies $`2^{b/12}f_n`$:

```math
q(b)=\frac{L(0)}{L(b)},\qquad 0.1\le q\le 10
```

Each key keeps $`q`$ for ±12 semitones in steps of a quarter of a semitone. Between the steps the program interpolates, and it moves to a new value with a time constant of 5 ms. Without a bend $`q=1`$. Vibrato does not change $`q`$, so the body still colours it.

**The instrument as a whole.** Evening out made 32 instruments louder or softer by 0.5 dB or more on average. Their fixed level was set back by the same amount.

## Results

Every key was played alone for 0.6 s at strength 89 with the usual room. Its loudness is the energy of these 0.6 s with the weighting of ITU-R BS.1770, both channels added. This is not the curve the program uses, and the time is longer, so the check is not the same calculation twice.

<img src="figures/keys.en.png" width="760" alt="Loudness of every key of four instruments against the mean. Before, the curves of cello, viola and classical guitar jump up and down between neighbours by up to nine or eleven decibels. After, they are much smoother. The accordion loses a few single dips at the top.">

**How to read it.** A flat line would mean that all keys sound equally loud. A real instrument is not flat either. What disturbs in a melody is the jump from one key to the next.

<img src="figures/steps.en.png" width="760" alt="Largest step between neighbouring keys before and after for the instruments that changed. Most fall, many from between five and twelve decibels to below four. A few rise by about one decibel.">

**How to read it.** Each row is one instrument. Further left is more even. Five instruments got worse by more than half a decibel: sitar (5.1 to 7.0 dB), rototom (1.0 to 2.2), tsuzumi (1.8 to 2.7), banjo (6.0 to 6.6) and bongos (0.7 to 1.3). The chart leaves out the instruments whose largest step changed by less than 0.5 dB.

**One number for each key.** For the cello, viola, reed organ, classical guitar, harp and mandolin we compared every third key before and after. After scaling by the best single factor, the difference was at least 73 dB below the sound on all of these keys but one. The exception is the highest mandolin key we tried (91), where it was 41 dB below; we did not look for the reason. So only the level has changed, not the tone.

**Bent keys.** We bent every key up by two semitones and compared it with the key it reaches. Over 2,943 keys of 84 instruments the median difference is 0.2 dB (0.5 before this study). It exceeds 6 dB on 6 keys instead of 23. The largest are 6.6 dB on the zither and 6.5 dB on the harp, 9.2 and 8.6 dB before.

**Plugins.** The check of the plugins on Windows and macOS compares the peak of one note with a published value. The levels of 84 instruments changed on purpose, so [peaks.csv](peaks.csv) gives their new values. They come from the program `render`, not from the plugins. With the version before this study the same program gives the published peaks of all 99 instruments within 0.0005.

## Other ways to do it

| Part | Built here | Run, not used | Described | Range |
| --- | --- | --- | --- | --- |
| Prediction at the ear | Sum of the two paths with phase, for the position of the key | Power of the four paths in bands of ±1 %: the step of the cello stayed at 10.1 dB | Play every key once in silence and measure it; a table made in advance; a model of loudness with masking | 1 to 64 paths |
| Width of the bands | ±1 % | ±9 %, ±0.3 % and single lines; below 1 % little changed | Width taken from the vibrato of the instrument or from the critical bands of hearing | 0 to 30 % |
| How much is evened out | All | 70 % of the way: 8.1 dB on the cello | A share for each instrument or register, a curve over the keys taken from real instruments | 0 to 100 % |
| When | Once for each key, before playing, as a curve over the bend | One number for each key. Bent by two semitones, key 65 of the classical guitar then came out 17.3 dB louder than key 67 | While playing, with a slow control of the level; at the press of the key for its strength | Bend ±1 to ±48 semitones, steps of 0.05 to 1 |
| Where | One factor on the whole key | – | On single partials, which also changes the tone; by moving the entry into the body; by moving a resonance | – |

The parts can be used with each other, for synthesis with modes, waveguides or finite differences, for sampled or recorded sources behind a calculated or measured body or room, in hardware or software.

## Limits

- Fifteen of the 84 instruments still have a step of 4 dB or more. The largest are marimba (9.1 dB, next to key 48, unchanged), zither (7.3), sitar (7.0), harp (6.7), banjo (6.6), ukulele (6.5) and classical guitar (6.1).
- The level is right for one strength. Softer or harder keys change their partials, so a small step can remain.
- Strings that ring along are not part of the prediction. We think that this is why plucked instruments keep larger steps than bowed ones. We did not test it.
- The instruments with their own engines are not covered: the piano, koto, violin, double bass, acoustic guitar, oud, electric piano, handpan and the newer drums and cymbals.
- Real instruments have louder and softer notes too, such as the wolf note of a cello. Evening them out is a choice for playing from a keyboard, not a copy of the instrument.
- A listener had preferred the cello and viola in the tone they have now ([I-095](../I-095/)). That is why only the level was touched.

## Sources

- ITU-R, *Recommendation BS.1770: Algorithms to measure audio programme loudness and true-peak audio level*, [itu.int/rec/R-REC-BS.1770](https://www.itu.int/rec/R-REC-BS.1770). We used the two filters for 48 kHz in the check. We did not open the document again for this study.

The body, its resonances and their sources are described in [I-077](../I-077/). No new literature or patent search was made for this study.

## Reproduce

```sh
git worktree add --detach OLD b388510
for tree in OLD .; do (cd $tree/shared/keisan && cargo build --release --locked); done
p=shared/keisan/target/release/render
python3 docs/disclosure/I-102/measure.py OLD/$p $p docs/disclosure/I-102/levels.csv
python3 docs/disclosure/I-102/measure.py OLD/$p $p docs/disclosure/I-102/levels.csv docs/disclosure/I-102/bends.csv
python3 docs/disclosure/I-102/peaks.py OLD/$p $p docs/disclosure/I-102/peaks.csv
python3 docs/disclosure/I-102/figures.py docs/disclosure/I-102/figures
(cd shared/keisan && cargo test --release --locked)
```

The test `neighbouring_keys_are_equally_loud` plays every key of five instruments and asks for steps below 5 dB. With the program before this study it fails for all five. The test `a_bent_key_is_as_loud_as_the_key_it_reaches` bends the keys of four instruments and asks for less than 7 dB. Before this study it fails on the classical guitar.

To undo this study, revert its commits. The levels of the keys return to what they were.

Code: Apache-2.0. No recordings, samples or trained models are used to make the sound.
