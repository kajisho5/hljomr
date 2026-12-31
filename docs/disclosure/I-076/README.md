# A grand piano calculated from strings, hammers and a soundboard

**HLJOMR · Defensive publication I-076 · 31 December 2026 JST**

[Source](../../../instruments/piano/keisan-grand/) · [88 notes](keys.csv) · [Four passages](phrases.csv) · [Manifest](../I-076.sha256) · [Verify the evidence](../#verify-the-publication-history)

This study starts the piano again from a separate design. It shares no sound-generating code with the earlier [physical model](../../../instruments/piano/physics/), Nocturne Response or Grand. Every sound comes from equations and fixed pseudo-random numbers. The source contains no recordings and reads none while playing.

The working name is **Keisan Grand**, from the Japanese word for calculation. The engine plays all 88 keys with continuous pedalling. A thin wrapper turns it into a CLAP and VST3 instrument with VOLUND. The existing pianos and their defaults are unchanged.

## Try it

Run this from the repository root with Rust, Python 3 and NumPy. Start with your speakers turned down. The script writes WAV files to the temporary folder and leaves the repository untouched.

```sh
set -eo pipefail
out=$(mktemp -d)
(cd instruments/piano/keisan-grand && cargo build --release --locked --offline -p grand-engine)
python3 docs/disclosure/I-076/measure.py instruments/piano/keisan-grand/target/release/render "$out"
for name in keys phrases; do cmp "$out/$name.csv" "docs/disclosure/I-076/$name.csv"; done
echo "Listen to the files in $out"
```

We used Linux on x86-64, Rust 1.100.1 and NumPy on Python 3. Another processor or toolchain can round differently, so the final comparison may report small changes.

Building the plugin also needs the VOLUND command line tool. Run `volund forge` in `instruments/piano/keisan-grand`. It generates the parameter code, so plain `cargo build` works only for the engine.

## How a note is made

All values below are design values chosen within the range of published examples. They do not describe a particular instrument. Units are SI unless noted. k is the MIDI key and n the partial number.

### 1. The hammer meets the string

[hammer.rs](../../../instruments/piano/keisan-grand/engine/src/hammer.rs) solves the contact at 384 kHz. For felt compression d the force is

`F = max(0, K (d^p + 4·10⁻⁵ d(d^p)/dt))`

The exponent p rises from 2.7 to 3.3 across the keyboard. K follows from the assumed compression at 25 N, multiplied by 0.45. The string is a set of modes with mass Z/(4 f₀), driven through its strike point and the hammer width. Contact ends when the string pushes the hammer away. No contact time is prescribed.

The force is calculated in advance for 16 hammer speeds from 0.25 to 7 m/s. During play the two nearest curves are mixed.

When a hammer returns to a string that is still ringing, the old vibration is reduced during contact by a factor from 0.75 in the bass to 0.4 at the top. The new force is added to what remains. If two hits on one key overlap, the larger force at each moment is used.

### 2. Two or three strings share the bridge

[design.rs](../../../instruments/piano/keisan-grand/engine/src/design.rs) tunes partials with `f_n = n f₀ sqrt((1 + B n²)/(1 + B))`. Internal loss is `rest + 0.21 f + 0.39 f²` per second, with f in kHz.

The strings of one key are detuned by roughly 0.35 to 1.1 cents and coupled through the soundboard admittance at that partial. For uncoupled rates d_j and coupling c, the engine solves

`∏(s − d_j) + c Σ_j ∏_{k≠j}(s − d_k) = 0`

The roots give the decay and frequency of each coupled mode. The residues give its starting strength. A fast early decay, a slower aftersound and gentle beating all follow from this step. No envelope is drawn by hand. Keys with one or two strings have an additional weak mode for motion parallel to the board.

### 3. The soundboard and room

The board is a statistical set of modes from 48 Hz to 17 kHz, with an average of 0.05 modes per hertz. Its impulse responses are calculated at five places along the bridge for two outputs. The same modes supply the bridge admittance in step 2, which links how long a partial lasts to where it sits on the board. Overall tone is shaped by a fixed curve.

The room is calculated from nine reflections per path and filtered pseudo-random noise with a frequency-dependent decay. [conv.rs](../../../instruments/piano/keisan-grand/engine/src/conv.rs) convolves both in blocks of 64 and 1024 samples. The work for each long block is spread over the following block at fixed sample positions. Total delay is 64 samples.

### 4. What the pedal releases

[grand.rs](../../../instruments/piano/keisan-grand/engine/src/grand.rs) keeps a second set of up to ten modes per key. The summed string output drives every key whose damper is raised. A key excludes its own output. Damper loss varies by partial with the contact position and scales with `(1 − lift)²`, so half-pedalling changes the decay continuously. Keys from MIDI 90 upward have no damper.

Low strings also excite two longitudinal modes between 14.6 and 16.4 times the fundamental, driven by the square of the transverse output, which levels off for very large motion. Within that range the engine picks the frequency furthest in effect from sums of two transverse partials. Without this choice a few keys roared when struck hard. Key-bed and damper noise are short filtered pseudo-random sounds. A smooth guard acts only above 0.9 of full scale and never lets the output exceed 1.

## What was measured

[keys.csv](keys.csv) contains 88 isolated notes at MIDI velocity 70 with the room and resonance off. [phrases.csv](phrases.csv) contains four passages with the default settings, including a SHA-256 of the 32-bit float samples.

| Check | Result |
| --- | --- |
| Contact time at 2 m/s | 2.77 ms on A0, 1.96 ms on C4, 0.50 ms on C7, 0.25 ms on C8 |
| Same performance in blocks of 1, 7, 32 or mixed sizes | Largest difference below 10⁻⁶ |
| Convolution against direct summation | Largest difference below 2 × 10⁻³ in the test signal |
| Loudest passage | Peak 0.758 of full scale, below the output guard |
| Twelve pedalled repeats of one key | Five keys and three intervals from 100 to 150 ms. The guard is never needed at force 0.8. At full force some cases exceed full scale before the guard, by less than a factor of two |
| Sample rates of 44.1, 96 and 192 kHz against 48 kHz | String level within 0.04 dB, room within 0.7 dB, key-bed noise within 0.9 dB |
| VOLUND quick checks | 12 passed, 0 failed, 11 not run |

The finished VST3 was also loaded in a separate host, pedalboard 0.9.26, and played the four passages from MIDI. The Satie passage differed from the offline render by at most 0.006 of full scale. We did not isolate the cause of that difference.

### Compared with real pianos

Two openly dedicated recordings, one from the Well-Tempered Clavier and one from the Goldberg Variations, were used as references. We analysed the first 30 seconds of [BWV 846](https://archive.org/details/bach-well-tempered-clavier-book-1), marked as public domain, and of the [Goldberg aria](https://archive.org/details/cassetteur-open-goldberg-v1), marked CC0. **They influenced the result.** We adjusted the tone curve, decay rates and stereo width while comparing broad statistics. No audio, spectrum or fitted waveform from them is stored in the engine or this repository.

Energy by band in dB, relative to the strongest band:

| Hz | 40–80 | 80–160 | 160–320 | 320–640 | 640–1280 | 1280–2560 | 2560–5120 | 5120–10240 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Recorded BWV 846 | −24.8 | −25.1 | −1.2 | 0.0 | −2.6 | −17.1 | −34.1 | −59.1 |
| Recorded Goldberg aria | −27.9 | −11.1 | −6.5 | 0.0 | −5.2 | −17.2 | −33.3 | −55.5 |
| Calculated BWV 846 | −41.6 | −21.4 | −10.2 | 0.0 | −6.1 | −21.3 | −35.9 | −61.0 |

We also ran a public audio classifier, [AST trained on AudioSet](https://huggingface.co/MIT/ast-finetuned-audioset-10-10-0.4593), on successive windows and averaged the scores.

| Sound | Piano | Electric piano |
| --- | --- | --- |
| Recorded BWV 846 | 0.529 | 0.422 |
| Recorded Goldberg aria | 0.699 | 0.391 |
| Calculated BWV 846 | 0.499 | 0.330 |
| Calculated Satie | 0.577 | 0.513 |
| Calculated chords | 0.300 | 0.251 |
| Calculated scale | 0.528 | 0.154 |

The classifier was consulted during tuning. Its score cannot show that a listener would hear a real piano. The loud chords score lowest. They scored 0.377 before the roaring bass keys were corrected.

## What failed along the way

- The first soundboard sent an identical signal to both outputs. Coherent radiation is now divided by the number of overlapping modes.
- Early versions decayed too slowly, were too bright when played softly and had too much room.
- On the highest notes the hammer noise carried 91% of the energy. After lighter, harder treble hammers and a separate noise level, 75% of the C8 energy was pitched.
- Changing the host block size changed the sound by up to −64.2 dBFS. The noise generator could stop only at a block boundary. Decisions about silence now happen every 512 samples. The [regression test](../../../instruments/piano/keisan-grand/engine/src/grand.rs) fails with the old behaviour and passes with the new one.
- A review before publication found more faults. The pedal could stay down after a host reset. Muted resonance froze and returned later. Overlapping hits on one key could erase a loud note or double it. One MIDI channel could release another channel's key. Rates below about 23 kHz gave invalid output. Each is corrected. Engine tests cover resonance, duplicate notes and sample rates. We checked pedal reset and channels by playing the VST3 in the separate host.
- Struck repeatedly in phase, one key exceeded full scale. We compared simple addition with an exploratory calculation of a hammer striking a moving string, which is not included here. For moderate strikes on six keys the string motion after twelve repeats was about 1 to 4 times that of a single strike, against 1 to 6 times for addition. The loss factors above were chosen from that result. The same calculation became unstable for some of the hardest strikes, so those cases remain unverified. An earlier test with weak random motion had suggested a loss of only 2 to 20% and was not representative.
- The first sample of the soundboard response counted twice as much as it should at 48 kHz and less at higher rates. Its contribution now stays at the 48 kHz amount, so the tone does not depend on the project rate.
- The loudest chord reached 2.58 times full scale before the output level was reduced.

## What remains uncertain

- **No listening test has been completed.** We do not claim that this piano sounds real.
- Attacks between 320 and 2560 Hz rise more slowly than in the two recordings.
- The calculated BWV 846 is weaker than both recordings from 40 to 80 Hz, from 160 to 320 Hz and from 640 to 2560 Hz.
- C8 contact may be too short. The board, felt and string values have not been calibrated against a real piano.
- Several parts were tuned rather than derived: the tone curve, the size of the longitudinal sound, the [88 level corrections](../../../instruments/piano/keisan-grand/engine/src/keys.rs), the room and the mechanical noise.
- Repeated notes add a new hammer force to the moving string. The hammer does not feel that motion, because its force was calculated for a string at rest. The loss at each repeat is a fitted factor.
- Soft and sostenuto pedals are not implemented. Windows, macOS and digital audio workstations are untested. The plugin has no release.

## Prior work

The ingredients are established. Weinreich described [coupled piano strings](https://ccrma.stanford.edu/~jos/CoupledStrings/Coupled_Piano_Strings.html) in J. Acoust. Soc. Am. 62 (1977). Chaigne and Askenfelt [simulated a struck string with a nonlinear hammer](https://web.phys.ntnu.no/~stovneng/TFY4160_2007/oving8/numerical_simulations_of_pianostrings_I.pdf) in J. Acoust. Soc. Am. 95, 1112 (1994). Van Duyne and Smith developed [commuted piano synthesis](https://ccrma.stanford.edu/~jos/pdf/vds95.pdf), including a calculated soundboard response. Bank, Zambon and Fontana published a [modal real-time piano](https://doi.org/10.1109/TASL.2010.2040524) with longitudinal string motion in 2010. The [I-074 review](../I-074/prior-art.md) covers related patents.

We publish this combination, its code and its limits. We make no claim of novelty, patentability or freedom to operate. No new patent search was performed for this study.

## Rights and rollback

The new code is covered by the repository's [Apache License 2.0](../../../LICENSE). The wrapper uses the existing VOLUND copy in [private-core](../../../instruments/piano/private-core/), with its [notices](../../../NOTICE). The engine has no third-party dependencies. The Bach and Satie passages are note lists written for this test.

To remove the experiment, delete `instruments/piano/keisan-grand` and its step in the [piano workflow](../../../.github/workflows/piano.yml) under a new study number. No other instrument depends on it.
