# Electric guitar, electric bass, clavinet and clavichord calculated from the string and from what hears it

**HLJOMR · Defensive publication I-094 · 1 January 2027 (JST)**

[日本語](README.ja.md) · [Program](../../../shared/keisan-wire/) · [Every key](keys.csv) · [Each instrument](instruments.csv) · [Waveforms](pulses.csv) · [Classifier scores](scores.csv) · [Predictions](predictions.csv) · [Manifest](../I-094.sha256) · [Verify the evidence](../#verify-the-publication-history)

**Prototype. Nobody had listened to it when this was written.** The first listening is in [I-095](../I-095/). These four instruments share one question: what turns the motion of a thin string into sound? In three of them it is a magnet with a coil, in the clavichord a small soundboard. [I-077](../I-077/) used a filter in place of the magnet. Here the distance between the string and the magnet is calculated, and the magnet responds to that distance. The instruments on the website and in the plugins have not changed.

| Found during the work | Change | Before | This study |
| --- | --- | --- | --- |
| The clavichord was quieter at a higher sample rate | The speed of the soundboard is taken at the middle of the step | 4.5 dB less at 96 kHz (key 57) | within 1 dB at 44.1, 48 and 96 kHz |
| Strings that had faded away still used the processor | Values below 10⁻¹² are set to zero at fixed times, and a released note ends when it is silent | 182 % of the playing time (electric guitar) | 10 % |
| A clavinet or clavichord key struck again at once was almost silent, because the end of the string was still raised | The old displacement decays separately, the new stroke starts from 0 | 0.006 against 0.132 for the first note (clavinet, first 0.1 s) | more than half of the first note, tested for all four |
| Plucking a sounding guitar string again made the output jump | The flux of the string at rest is the starting value, so no sample has to be skipped | 0.21 to 0.045 within two samples | no larger step than in the sound before |
| The blade and the bridge were at the same end of the string in the equations | Alternating sign for the blade | – | level table and all measurements made again |
| The overtones of the clavichord were missing | Lowest resonances of the board made heavier, as they were far too light | partials 4 to 12 at −31 to −47 dB (key 48, loud) | −5 to −19 dB |
| The level table also contained the distortion of the amplifier, so loud and soft keys were not evened out alike | The table is made with the distortion switched off | – | 0.5 dB between all keys |

Words used here: **Built** means that the code exists and its tests pass. **Run** means that we tried it and give the result. **Described** means that we did not build it.

## How it works

<picture><source media="(prefers-color-scheme: dark)" srcset="figures/wire.dark.svg"><img src="figures/wire.light.svg" width="440" alt="Signal path. A finger, plectrum or metal blade moves the string. Up to 199 vibrations are advanced exactly. A magnet and coil, or a soundboard, picks them up. The coil resonates. An amplifier and speaker, or the air, follow, and then the room."></picture>

| Symbol | Meaning | Unit |
| --- | --- | --- |
| $`q_n,\ \omega_n,\ \sigma_n`$ | size, angular frequency and decay rate of vibration $`n`$ of the string | m, 1/s, 1/s |
| $`L,\ T,\ \mu`$ | sounding length, tension and mass per length of the string | m, N, kg/m |
| $`E,\ d`$ | stiffness of steel, diameter of the core | Pa, m |
| $`x_p,\ x_m`$ | place where the string is plucked, place of the magnet, from the bridge | m |
| $`w_p,\ w_m`$ | width of the finger or plectrum (1.5 mm), width of the magnet (7 mm) | m |
| $`F,\ y_0`$ | force of the finger, position of the end that the metal blade lifts | N, m |
| $`y,\ g,\ s`$ | string above its rest at the magnet, distance to the magnet, offset | m |
| $`\Phi,\ e`$ | magnetic flux through the coil and its voltage, both in free units | – |
| $`\Delta`$ | one step, 1/sample rate | s |

## String

**S1. Vibrations.** The tension follows from the length, the mass and the pitch of the key, $`T=\mu(2Lf)^2`$. Stiffness raises the upper partials. Between two steps each vibration turns and shrinks exactly.

```math
\ddot q_n + 2\sigma_n\dot q_n + \omega_n^2 q_n = \frac{2}{\mu L}F_n, \qquad
\omega_n = 2\pi n f\sqrt{1+Bn^2}, \qquad B = \frac{\pi^2}{T L^2}\cdot\frac{E\pi d^4}{64}
```

```math
\sigma_n = a_0 + a_1\frac{f_n}{1\,\mathrm{kHz}} + a_2\Big(\frac{f_n}{1\,\mathrm{kHz}}\Big)^2
```

Partials above 0.42 times the sample rate, and above 20 kHz, are left out.

**S2. Plucked string.** The finger pulls for 6 to 10 ms, then lets go within 0.1 to 0.5 ms (guitar) or 0.5 to 1.8 ms (bass). Stronger notes pull harder and let go faster.

```math
F_n = F(t)\,\sin\frac{n\pi x_p}{L}\;e^{-\frac12\left(w_p n\pi/L\right)^2}
```

A second set with 0.04 % higher frequencies stands for the sideways motion. It gets 45 % of the force, and the magnet sees 15 % of it.

**S3. Struck and held string.** In the clavinet and the clavichord a metal part hits the string and stays there. It is at the same time the hammer and the end of the string. The end moves from 0 to $`y_0`$, which acts on each vibration like a force:

```math
F_n = (-1)^{n+1}\,T\,\frac{n\pi}{L}\,y_0(t), \qquad
y_0(t) = \frac{v_0 t_s}{2}\left[1-\Big(1-\frac{t}{t_s}\Big)^2\right]\ \text{for } t<t_s
```

Places are counted from the bridge. The blade is at the other end, which gives the alternating sign. The blade arrives with the speed $`v_0`$ and is stopped after $`t_s`$ by the string and the key. Here $`v_0`$ and $`t_s`$ follow from the strength of the note. We did not solve the push of the string on the key. When the key is released, the end returns within a few milliseconds and the wool around the string stops it. When the same key is struck again, the old displacement keeps returning to 0 and the new stroke starts from 0, so a fast repeat is as loud as the first note.

| Instrument | Keys | Strings (m) | Mass (g/m) | Excitation | Decay $`a_0, a_1, a_2`$ (1/s) |
| --- | --- | --- | --- | --- | --- |
| Electric guitar | 40–88 | 6 × 0.648 | 6.75 to 0.40 | 90 mm from the bridge, 0.4 to 1.8 N | 0.45, 0.35, 0.10 |
| Electric bass | 28–67 | 4 × 0.864 | 33 to 6 | 170 mm, 1.5 to 7 N | 0.35, 0.8, 0.45 |
| Clavinet | 29–89 | 0.75 to 0.10 | 9 to 0.45 | blade, 0.35 to 2.4 m/s, 1.1 to 0.45 ms | 2.2, 1.4, 0.3 |
| Clavichord | 36–89 | 1.05 to 0.13, two per key, 2 cents apart | 2.1 to 0.36 | blade, 0.15 to 1 m/s, 1.4 to 0.6 ms | 1.3, 0.55, 0.06 |

These are design values near common instruments. We did not measure an instrument. A fret shortens the string to $`L\,2^{-k/12}`$. A new note goes to a free string, and a string plays one note at a time.

## Magnet and coil

**S4. Flux.** The coil sees the string over the width of the magnet. The flux falls with the distance. The voltage is its change.

```math
y = \sum_n q_n \sin\frac{n\pi x_m}{L}\;\frac{\sin(w_m n\pi/2L)}{w_m n\pi/2L}, \qquad
\Phi = \frac{1}{\left(1+\dfrac{y+s}{g}\right)^2}, \qquad e = \frac{d\Phi}{dt}
```

Near the magnet the flux rises faster than it falls far away. A loud note therefore gets partials that the string does not have at that place. Partials with a node at the magnet are weak, which gives each pickup position its own colour. The ratio is limited to −0.7 to 4, so the string never passes through the magnet.

| Instrument | $`x_m`$ (mm) | $`g`$ (mm) | $`s`$ (mm) | Coil resonance | Speaker |
| --- | --- | --- | --- | --- | --- |
| Electric guitar | 160 | 8 | 0.8 | 3.8 kHz, Q 2.2 | 90 Hz to 4.8 kHz |
| Electric bass | 190 | 6 | 1.0 | 3.0 kHz, Q 1.4 | 35 Hz to 3.5 kHz |
| Clavinet | 150 | 8 | 0.8 | 5.2 kHz, Q 1.1 | 130 Hz to 6 kHz |

**S5. Coil.** The inductance and capacitance of the coil and cable form a low-pass filter of second order with a peak.

**S6. Amplifier.** A tube is replaced by $`\tanh`$. The new partials would fold back at half the sample rate. We therefore use the mean of the curve between two samples, which lowers that noise.

```math
u_k = \frac{H(x_k)-H(x_{k-1})}{x_k-x_{k-1}}, \qquad H(x)=\ln\cosh x
```

Four filters stand for the loudspeaker: one resonance, one bright region and two that remove the top.

<img src="figures/pulses.en.png" width="820" alt="Waveforms of the electric guitar and the clavinet, soft and loud, three periods. The loud waves are larger and have more and sharper small peaks than the soft ones.">

**How to read it.** The same key, soft and loud. If loudness were only a gain, the dark line would be a stretched copy of the light one. It has more small peaks, so a loud note is also brighter.

## Clavichord board

**S7. Force at the bridge and the middle of the step.** The string pulls at the bridge with $`\sum_n T (n\pi/L)\,q_n`$. The board is the one of [I-086](../I-086/): three low resonances and a statistical row above 480 Hz. Its program returns the speed before the force of the step has acted. A force that stands still then seems to move the board a little, and the error is larger at a lower sample rate. Half a step is added:

```math
v = v^- + \frac{\Delta}{2}\sum_m \phi_m\,o_m\,F
```

with $`\phi_m`$ the reach of resonance $`m`$ at the bridge and $`o_m`$ its way to the ear.

<img src="figures/harmonics.en.png" width="860" alt="Level of partials 1 to 12 at three strengths for the four instruments. In the electric bass the upper partials rise by up to 20 dB with strength, in the guitar and clavinet by up to about 10 dB. In the clavichord the fifth partial is the strongest.">

**How to read it.** Each group is one partial, soft to loud from light to dark. All bars are relative to the strongest partial. If the three bars of a group have the same height, strength does not change that partial's share. It changes most in the electric bass. The guitar's seventh partial is weak because of where it is plucked and heard. On the clavichord the board favours the fifth partial of this key.

## Level of each key

One constant gain per key evens out the level at a medium strength, with the distortion switched off. The level is the energy of both channels in the first 0.4 s, in which sound below about 150 Hz counts less. [keys.csv](keys.csv) gives the left channel without that weighting, so its steps are larger (up to 6.1 dB in the clavichord). All 612 notes lie within 20 cents. The tests require 6 cents for a soft note on every fifth key.

## Spectrograms

The I-077 passage, same notes and equal loudness. Left: I-077. Right: this study.

| Instrument | I-077 | This study |
| --- | --- | --- |
| Electric guitar | <img src="spectrograms/electric-guitar-old.webp" width="380" alt="Electric guitar, I-077."> | <img src="spectrograms/electric-guitar-new.webp" width="380" alt="Electric guitar, this study: partials up to 6 kHz that last longer."> |
| Electric bass | <img src="spectrograms/electric-bass-old.webp" width="380" alt="Electric bass, I-077: a click up to 6 kHz at each note."> | <img src="spectrograms/electric-bass-new.webp" width="380" alt="Electric bass, this study: partials up to 3 kHz that last, no click."> |
| Clavinet | <img src="spectrograms/clavinet-old.webp" width="380" alt="Clavinet, I-077."> | <img src="spectrograms/clavinet-new.webp" width="380" alt="Clavinet, this study: partials up to 9 kHz, a short noise when keys are released."> |
| Clavichord | <img src="spectrograms/clavichord-old.webp" width="380" alt="Clavichord, I-077."> | <img src="spectrograms/clavichord-new.webp" width="380" alt="Clavichord, this study: partials up to 12 kHz, a short noise when keys are released."> |

**How to read it.** Time runs to the right and pitch goes up. Brighter means louder. The thin vertical lines near 6.9 s are the metal parts leaving the strings.

## An automatic listener

<img src="figures/scores.en.png" width="760" alt="Classifier score of the four instruments. Electric bass 0.02 to 0.52, electric guitar 0.24 to 0.38, clavichord 0.05 to 0.02, clavinet 0.38 to 0.50.">

**How to read it.** Each row is one instrument. Blue to the right of grey means that the classifier finds the instrument easier to recognise now.

Electric bass, electric guitar and clavinet rose. The first two are now ranked first and the clavinet second. The clavichord fell. The model is the [AST model](https://huggingface.co/MIT/ast-finetuned-audioset-10-10-0.4593) used in I-086. We looked at its scores while choosing values, so they are not independent evidence. It has no class for clavinet or clavichord. We used the nearest ones, given in [scores.csv](scores.csv). With two magnets and less damping the clavinet was taken for a guitar (0.06), so one magnet and more damping were chosen. Its distance from the bridge was also chosen by this score: 35 mm gave 0.10, 85 mm 0.15 and 150 mm 0.50.

[predictions.csv](predictions.csv) states which version we expect a listener to prefer, written before anyone listened. The test is described in [I-090](../I-090/).

## Other ways to do it

| Part | Built here | Run, not used | Described | Range |
| --- | --- | --- | --- | --- |
| String | Sum of vibrations, two directions | – | Digital waveguide, grid in space and time, coupling between the directions, tension that rises with the swing | 20 to 1,000 partials |
| Blade | Given motion of the end | – | Mass of key and blade solved with the string, pitch that rises with finger pressure, rattle | $`v_0`$ 0.05 to 5 m/s, $`t_s`$ 0.1 to 10 ms |
| Magnet | $`(1+x)^{-2}`$, one place | $`g`$ of 4.5 and 14 mm; two places in the clavinet; $`x_m`$ of 35 and 85 mm | Table, measured curve, field of a dipole or a bar, pull of the magnet on the string, two coils with opposite sign | $`g`$ 1 to 20 mm, exponent 1 to 4 |
| Coil | Second-order filter | – | Circuit with volume, tone, cable and input of the amplifier; eddy currents | 1 to 12 kHz, Q 0.5 to 6 |
| Amplifier | $`\tanh`$ with the mean between samples | Without distortion | Circuit equations, several stages, sagging supply, oversampling, measured loudspeaker, learned model | drive 0 to 1,000 |
| Board | Resonances, half-step correction | Without correction (level depends on the sample rate) | Plate on a grid, measured response, string and board solved together | – |
| Correction per key | Table made by playing every key | Table with distortion | Correct the force or speed, correct while playing | ±60 dB |

Any of these parts can be used with the others, in any number of strings, on a processor, graphics chip or dedicated circuit, and with keys, frets, sensors, a score or a program as input. Parameters may be set by hand, by a search or by a learned model.

## Limits

- This was written before anyone listened; see [I-095](../I-095/). A better number does not mean a better sound.
- Sizes, flux curve, coil and speaker are design values. We measured no real instrument.
- The string does not feel the board or the magnet. In a real instrument the board takes energy from the string and the magnet pulls at it.
- On a clavichord the finger can raise the pitch after the blow. This program only has a pitch bend for all notes.
- Slides, palm muting, slapping, fret noise, pickup switches and feedback are missing.
- The timing of the blade follows a fixed curve. It does not depend on the string.
- The mean between samples lowers folded partials but does not remove them. We did not measure by how much.
- For the passages above, one core spent 7 % to 10 % of the playing time.

## Sources

We checked that these records exist and match their titles. We did not open the full papers, so the equations above are our own derivation from general textbook physics and not quotations.

- N. G. Horton, T. R. Moore, *Modeling the magnetic pickup of an electric guitar*, Am. J. Phys. 77, 144–150 (2009), [doi:10.1119/1.2990663](https://doi.org/10.1119/1.2990663)
- L. Gabrielli, V. Välimäki, H. Penttinen, S. Squartini, S. Bilbao, *A digital waveguide-based approach for Clavinet modeling and synthesis*, EURASIP J. Adv. Signal Process. 2013, 103, [doi:10.1186/1687-6180-2013-103](https://doi.org/10.1186/1687-6180-2013-103)
- S. Thwaites, N. H. Fletcher, *Some notes on the clavichord*, J. Acoust. Soc. Am. 69, 1476–1483 (1981), [doi:10.1121/1.385781](https://doi.org/10.1121/1.385781)
- C. d’Alessandro, *On the dynamics of the clavichord: From tangent motion to sound*, J. Acoust. Soc. Am. 128, 2173–2181 (2010), [doi:10.1121/1.3478783](https://doi.org/10.1121/1.3478783)
- S. Bilbao, F. Esqueda, J. D. Parker, V. Välimäki, *Antiderivative antialiasing for memoryless nonlinearities*, IEEE Signal Process. Lett. 24, 1049–1053 (2017), [doi:10.1109/LSP.2017.2675541](https://doi.org/10.1109/lsp.2017.2675541)

## Reproduce

```sh
(cd shared/keisan-wire && cargo test --release --locked && cargo build --release --locked)
(cd shared/keisan && cargo build --release --locked)
python3 docs/disclosure/I-094/measure.py                 # keys.csv, instruments.csv, pulses.csv
python3 docs/disclosure/I-094/measure.py pieces OUT       # both models, same notes
python3 docs/disclosure/I-094/figures.py charts docs/disclosure/I-094/figures
python3 docs/disclosure/I-094/figures.py spectrograms OUT docs/disclosure/I-094/spectrograms
```

The 7 tests check, for every instrument, pitch, level of each key, growth with strength, block length, sample rate, silence after release and reset, and that a string plays one note. To undo this study, revert its commit. No released instrument uses this program.

Code: Apache-2.0. No recordings, samples or trained models were used to make the sound.
