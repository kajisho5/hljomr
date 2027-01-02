# Fourteen contact models become playable instruments

**HLJOMR · Defensive publication I-096 · 2 January 2027 (JST)**

[日本語](README.ja.md) · [Shared engine](../../../shared/keisan/) · [Plugins](builds.csv) · [Comparison with the study programs](match.csv) · [Cost](cost.csv) · [Manifest](../I-096.sha256) · [Verify the evidence](../#verify-the-publication-history)

[I-089](../I-089/) and [I-091](../I-091/) calculate the contact between finger, bow or beater and the instrument. They were separate programs that turned a list of notes into a file. This study puts 14 of them into the shared engine, so that the web page, the plugins and the `hljomr` command play them. It describes what had to be solved on the way: silence that costs nothing, cymbals that do not pile up, drums that start in time, and a result that does not depend on how the host divides the time.

Only versions that one person preferred in a blind comparison were taken ([I-095](../I-095/)). They are the steel-string guitar, oud, violin, double bass, handpan, electric piano, kick drum, snare drum, floor tom, tom-tom, taiko, crash cymbal, ride cymbal and tam-tam.

| Found during the work | Change | Before | This study |
| --- | --- | --- | --- |
| Drums took long to start | One set of vibration shapes serves every key | 1.69 s of processor time (kick drum) | 0.29 s |
| A drum used the processor for vibrations that had died away | Vibrations are ordered by decay, and the fastest groups rest first | 84 % of the playing time (taiko) | 14 % |
| A snare hit after silence depended on the block length | The end of a note is decided at fixed samples and not once per call | −58 dB between blocks of 1 and 7 samples | below −120 dB |
| A snare drum never became silent for the program | The constant pressure under the head is subtracted before the level is measured | the calculation never stopped | rests after the decay |
| The energy test failed for the snare drum | Energy is taken with positions and speeds of the same instant | rises of up to 35 % at 48 kHz that vanished at 384 kHz | the test passes with its limit unchanged |
| The chosen snare wires had not been copied | Mass and pull of the wires set to the values in [round2.csv](../I-095/round2.csv) | −18 dB difference from the chosen sound | −130 dB or less |
| The pitch wheel did not bend all notes | The shared engine passes the bend to every sounding note | only the last string of a chord; nothing in the handpan and electric piano | every note, as in the replaced models, tested for six instruments |
| A new level table changed four chosen sounds | The range of beater speeds of these four is kept | up to 7 dB more treble (tam-tam) | as chosen |

Words used here: **Built** means that the code exists and its tests pass. **Run** means that we tried it and give the result. **Described** means that we did not build it.

## How it works

<picture><source media="(prefers-color-scheme: dark)" srcset="figures/adopt.dark.svg"><img src="figures/adopt.light.svg" width="440" alt="Signal path. Notes, pitch bend and knobs are passed on every 32 samples. The contact is solved in every sample. Vibrations of the string, bar, plate or skin rest when they have died away. Body and room follow. Every 512 samples the program checks for silence."></picture>

| Symbol | Meaning | Unit |
| --- | --- | --- |
| $`v_n,\ u_n`$ | speed of vibration $`n`$ and its displacement times $`\omega_n`$ | m √kg/s |
| $`\omega_n,\ \sigma_n`$ | angular frequency and decay rate | 1/s |
| $`o_n`$ | reach of vibration $`n`$ to the two ears | – |
| $`R`$ | length of the decay set by the Ring knob, 0.05 to 2 | – |
| $`\Delta`$ | one step | s |
| $`a,\ T,\ \mu_0`$ | radius, tension and mass per area of a drum head | m, N/m, kg/m² |
| $`J_m`$ | Bessel function of order $`m`$ | – |
| $`p,\ \bar p`$ | pressure at an ear and its slow mean | Pa |

**P1. Common interface.** Each model offers the same few actions: start a note, release it, stop it at once, silence the strings, silence the room, reset, and fill up to 32 samples. An instrument file points to its dimensions. Only the model that an instrument uses becomes part of its plugin. All memory is reserved at the start.

**P2. Ring knob.** The decay can change while a note sounds, without a new start. Each vibration turns by the same angle and shrinks by a changed amount.

```math
e^{-\sigma_n\Delta}\ \longrightarrow\ e^{-\sigma_n\Delta/R} = e^{-\sigma_n\Delta}\,e^{-\sigma_n\Delta\,(1/R-1)}
```

For the violin and the double bass the same knob sets the depth of the vibrato. The pitch wheel moves every sounding note. In the struck models each vibration turns by a further angle $`\omega_n\Delta\,(2^{b/12}-1)`$ for a bend of $`b`$ semitones, without a change of size.

Violin and double bass follow a bow: keys pressed within 30 ms sound as a chord, and a later key continues the earlier note as a slur. The models they replace played every key as a separate voice, so a melody over a held chord now needs a second instance.

**P3. Rest.** Every 512 samples the program looks at the largest output since the last look. Below −120 dB, with nothing touching the instrument, the room is cleared and the calculation stops until the next note. A drum has air pressure under its head that hardly changes. It is no sound, so a slow mean is subtracted first (12 Hz):

```math
\bar p_k = \bar p_{k-1} + 2\pi\,12\,\Delta\,(p_k-\bar p_{k-1}), \qquad \text{level} = \textstyle\sum_k (p_k-\bar p_k)^2
```

**P4. Vibrations that rest.** High vibrations of a drum die in a few hundredths of a second, low ones in one or two seconds. The vibrations are sorted by $`\sigma_n`$ and handled in groups of eight. Every 32 samples the last group $`G`$ is dropped while

```math
\sum_{n\in G}\big(|v_n|+|u_n|\big)\,\omega_n\,|o_n| < 10^{-7}
```

A new hit wakes all groups. This is allowed only where vibrations do not act on each other after the hit. Snare wires, the bending of cymbals and tam-tams, the curved face of the handpan and the magnet of the electric piano use small vibrations too, so those instruments keep all groups.

**P5. A limit on ringing notes.** A drum key does not stop when it is released, and 20 keys of cymbals could ring together. The kick, snare, toms and taiko ring at most 4 notes, cymbals 3 and the tam-tam 2. When one more is struck, the oldest loses 60 dB in 25 ms and stops after 50 ms. A hit on a key that still rings acts on the moving instrument, as on a real one.

**P6. One shape for all keys.** The shapes of a drum head depend on how mass is spread over it, not on size or tension. They are calculated once with radius 1 and tension 1. With the eigenvalue $`\lambda_{mr}`$ of shape $`m,r`$ in vacuum:

```math
\omega_{mr}^2 = \frac{T}{\mu_0\,a^2}\,\lambda_{mr}, \qquad
\phi_{mr}(\rho) = \sum_{\kappa} c_{mr}(\kappa)\,J_m(\kappa\rho)
```

The air adds mass and takes energy for each key from the stored $`c_{mr}`$. The path to both ears shares its sums.

**P7. Table of Bessel functions.** The table was made by numerical integration. Now a downward recurrence starts at a high order with an arbitrary small value, and a known sum gives the scale. A test compares it with the integral.

```math
J_{m-1}(x) = \frac{2m}{x}J_m(x) - J_{m+1}(x), \qquad J_0(x) + 2\sum_{k\ge1}J_{2k}(x) = 1
```

**P8. Fixed times.** A host may ask for 1 sample or 2,048. Everything that switches, such as the end of a note, rests, and values set to zero, happens when a counter reaches a multiple of 32 or 512. Snare wires and bent cymbals enlarge tiny differences, so a switch that moves by one sample can be heard as another sound after the next hit.

## Cost

<img src="figures/cost.en.png" width="860" alt="Two bar charts for 14 instruments. Starting: kick, snare, toms and taiko fall from about 1.7 to 2.1 s to 0.25 to 0.31 s, cymbals and tam-tam from 0.74 to 0.1 s, the others stay below 0.3 s. Load: kick 28 to 4, floor tom 65 to 9, tom-tom 47 to 6 and taiko 84 to 14 percent; snare, cymbals and tam-tam stay between 42 and 67 percent.">

**How to read it.** Left: processor time before the first note can sound. Right: share of one core while eight notes, half a second apart, sound and die away. Shorter bars are better. Grey is the study program, blue the program of this study. [cost.csv](cost.csv) gives the numbers.

The drums without wires gained most. The snare drum, cymbals and tam-tam are still heavy, because their small vibrations matter (P4).

In the browser build, which Node.js ran on the same kind of server core:

| Instrument | Start (ms) | One note (%) | Six notes (%) |
| --- | ---: | ---: | ---: |
| Koto, for comparison | 98 | 8 | 11 |
| Steel-string guitar | 95 | 5 | 8 |
| Oud | 110 | 5 | 10 |
| Violin | 69 | 7 | 10 |
| Double bass | 69 | 7 | 10 |
| Handpan | 79 | 4 | 13 |
| Electric piano | 284 | 3 | 6 |
| Kick drum | 325 | 2 | 6 |
| Snare drum | 311 | 16 | 49 |
| Floor tom | 291 | 3 | 10 |
| Tom-tom | 334 | 3 | 11 |
| Taiko | 395 | 5 | 18 |
| Crash cymbal | 103 | 22 | 62 |
| Ride cymbal | 103 | 20 | 58 |
| Tam-tam | 109 | 30 | 75 |

These are single runs. In the first block after a hit the load is higher: a block of 128 samples took up to about five times its own duration for the snare drum, two and a half times for the tam-tam and about once for the kick. The larger buffers of a browser cover this on the server. A slow phone may drop out.

## Same sound as in the comparison

[match.csv](match.csv) compares the shared engine with the study program for the same five notes, after one gain. The guitar, oud and violin agree within rounding, 145 to 149 dB below the signal. The double bass, handpan, electric piano, drums and cymbals differ by 58 to 65 dB below it. The causes were not separated; P3 and P4 are among the changes. The tam-tam differs by only 14 dB. The reason is given below.

The gain of each instrument was set so that it is as loud as the instrument it replaces, within 0.3 LU over these notes. The ride cymbal is the exception. At equal loudness its strokes passed the limiter by a factor of up to 3.5, so it is 10 LU quieter here.

The crash, ride and tam-tam are chaotic: a rounding error in the last digit grows until the waveforms differ. For the tam-tam the faster start alone leaves a residue of −10 dB, while every octave band keeps its level within 0.5 dB. We do not know whether anyone can hear this. A single note is less sensitive. Changing the strength of the hit by one part in ten million or in a million moved its peak by less than 0.001 dB, so the Windows and macOS check keeps its limit of 0.1 dB.

## Spectrograms

Five notes at equal loudness, for the four instruments whose values were changed after the first comparison. Left: I-077. Right: this study.

| Instrument | I-077 | This study |
| --- | --- | --- |
| Kick drum | <img src="spectrograms/bass-drum-old.webp" width="380" alt="Kick drum, I-077."> | <img src="spectrograms/bass-drum-new.webp" width="380" alt="Kick drum, this study. Each stroke starts with a narrow vertical line, and a faint cloud up to about 6 kHz follows for a quarter of a second."> |
| Snare drum | <img src="spectrograms/snare-drum-old.webp" width="380" alt="Snare drum, I-077."> | <img src="spectrograms/snare-drum-new.webp" width="380" alt="Snare drum, this study. The wires give a short bright burst up to 12 kHz. Above 3 kHz it fades much faster than before."> |
| Taiko | <img src="spectrograms/taiko-old.webp" width="380" alt="Taiko, I-077."> | <img src="spectrograms/taiko-new.webp" width="380" alt="Taiko, this study. The energy lies below about 2 kHz, in separate lines, with a faint trace near 4 kHz."> |
| Tam-tam | <img src="spectrograms/tam-tam-old.webp" width="380" alt="Tam-tam, I-077."> | <img src="spectrograms/tam-tam-new.webp" width="380" alt="Tam-tam, this study. The sound starts low and climbs to 12 kHz over two seconds, in separate lines. Before, it filled the whole range within 0.7 s."> |

**How to read it.** Time runs to the right and pitch goes up. Brighter means louder.

## Plugins

[builds.csv](builds.csv) lists the 14 plugins built on Linux, their size, the result of the VOLUND checks and the peak of one note in a second host. Each file is 1.64 to 1.81 MB. No VOLUND check failed; 11 or 12 passed and the rest did not apply. After a reset every plugin repeats the same sound. These rows replace those of [I-079](../I-079/builds.csv) for the same instruments.

## What was left out

- **Six wind instruments.** The clarinet, flute, shakuhachi, pipe organ, trumpet and horn that the listener preferred were drafts. Their blowing and dimensions were changed afterwards ([I-093](../I-093/)), and the waveforms differ by up to 6 dB in some bands. They need a new comparison.
- **Classical guitar.** The later model was called terrible in the second round, and the fourth round chose the earlier one.
- **Banjo.** The later model won, with the remark that it has too little metal.
- **Frame drum.** The later model won, but the listener did not know the instrument.
- **Piano.** The softer hammer won, but all versions sounded strange. It is being compared with measured recordings.

## Other ways to do it

| Part | Built here | Run, not used | Described | Range |
| --- | --- | --- | --- | --- |
| Joining | One interface, one pointer per instrument | One branch per model inside the engine (every plugin then contained every model) | Separate process, generated code, shared library | 1 to 1,000 samples per call |
| Rest of the model | Largest output over 512 samples, slow mean subtracted | Without subtracting the mean (the snare drum never rested) | Energy, estimate from the decay rates, loudness with masking | −60 to −160 dB |
| Rest of vibrations | Groups of 8 sorted by decay | – | Sorted by frequency or by loudness, lower sample rate for low vibrations, masking, graphics chip | groups of 1 to 64 |
| Limit | Oldest note fades in 50 ms | No limit (many cymbals at once took more than one core) | Quietest note, loudness, budget of processor time, one plate for all hits | 1 to 128 notes, 1 ms to 1 s |
| Shapes | One normalised set | One set per key | Table in the program, closed formulas, finite elements, learned model | 1 to 5,000 shapes |
| Bessel functions | Downward recurrence | Integration (slower) | Series, asymptotic formulas, library | – |
| Decision times | Every 32 and 512 samples | Once per call (sound depended on the block length) | Every sample, time stamps | 1 to 8,192 samples |

Any of these parts can be used with the others and with strings, bows, plates, bars, skins, tubes, reeds or electric pickups, in hardware or software, controlled by keys, sensors, a score or a program.

## Limits

- One person chose the sounds. No comparison with real instruments was made for these 14.
- The server was shared. Times are the lowest of three runs, not a benchmark.
- iPhones, Safari and Firefox were not tested.
- A drum that is not among the 14 keeps the earlier model, so drum sets made from both may not match.
- The slur of the bowed instruments cannot be switched off.
- The limit of ringing notes can be heard as a cymbal that stops early in very fast playing.
- Instruments with snare wires or bent plates do not profit from P4.

## Sources

The methods are general numerical practice. We checked that this record exists and matches its title. We did not open the full text.

- F. W. J. Olver, *Error Analysis of Miller’s Recurrence Algorithm*, Math. Comp. 18, 65–74 (1964), [doi:10.2307/2003406](https://doi.org/10.2307/2003406)

The sources of the models are in I-089 and I-091. No new patent search was made for this study.

## Reproduce

```sh
for part in keisan keisan-pluck keisan-bow keisan-strike; do (cd shared/$part && cargo test --release --locked && cargo build --release --locked); done
python3 docs/disclosure/I-096/measure.py OLD     # match.csv. OLD: checkout of 7127c85 with its shared/keisan built
python3 docs/disclosure/I-096/cost.py OLDER      # cost.csv. OLDER: checkout of the commit of I-091
python3 docs/disclosure/I-096/measure.py OLD PIECES  # also keeps the sound files
python3 docs/disclosure/I-096/figures.py charts docs/disclosure/I-096/figures
python3 docs/disclosure/I-096/figures.py spectrograms PIECES docs/disclosure/I-096/spectrograms
```

To undo this study, revert its commit. The 14 instruments then sound as in I-077.

Code: Apache-2.0. No recordings, samples or trained models were used to make the sound.
