# HLJOMR

[日本語](README.md) · English · [Apache-2.0](LICENSE)

[100 instrument designs](instruments/) · [9 ensemble plans](ensembles/) · [Model equations and test procedures](docs/acoustics/) · [Disclosure history](docs/disclosure/)

HLJOMR is a research project exploring how musical instruments produce sound. The name comes from the Old Norse [hljómr](https://oldnorsedictionary.com/home/word/hljomr), meaning sound or melody. Its first instrument, **Nocturne Lab**, is an 88-key grand piano built in Rust.

Our second instrument is a [bowed violin](instruments/violin). The first prototype models one string at a time. You can hear how moving the bow toward the bridge changes the sound of the same A4. The [372 test strokes](instruments/violin/results.csv) cover all four strings.

[Listen to the other 98 instruments](shared/voices/) with a single Rust command. These first studies cover bows, plucked strings, winds and percussion. The [392 reference renders and 294 additional checks](docs/disclosure/I-056/) check that isolated notes sound and decay at several pitches and touch settings. Instrument realism, ensemble playback and plugin support for these voices remain open.

When a hammer strikes a string, vibration travels through the bridge to the soundboard. The soundboard can set other strings in motion, even when their keys are untouched. Nocturne Lab simulates this interaction and explores how microphone position and the player's posture affect what a listener hears. Recordings of a real piano serve as references for evaluating the synthesized sound.

[Experiment index](instruments/piano/live-wasm/study/README.md) · [Measurements for all 88 keys](instruments/piano/live-wasm/study/scale1500/keys.csv) · [Real-time performance](docs/PERFORMANCE.md)

The research notes and technical guides linked below are in Japanese. The measurement tables use English column names.

## Research findings

### Which overtones linger in the treble?

C♯6 sounded metallic while D♯6 thinned into a nearly pure tone. Model 1761 adjusts how strongly each key radiates its second partial and how quickly that partial decays. It preserves tuning and softens the initial attack on the highest keys.

We measured 34 keys at three velocities over four time windows. For each key we compared the second partial with its fundamental. At medium velocity, the mean absolute difference in that ratio between adjacent keys from B5 to G6 fell from 7.17 to 2.12 dB at 350–650 ms. At high velocity it rose from 3.26 to 3.30 dB at 750–1,000 ms. Listening tests are still needed to judge how natural the result sounds.

[Methods and measurements](instruments/piano/live-wasm/study/colour1761/README.md) · [Play D♯6 in the listening room (owner only)](https://nocturne-lab-piano-11.orangefly131.chatgpt.site/studio.html?model=1761&note=87&strike=medium)

### How smoothly does the tone change from key to key?

When we played C6, C♯6 and D6 at matching velocities, C♯6 stood out. In model 1759 we adjusted the direct sound of 14 keys. The ratio of high to low frequency energy on C♯6 went from 11.04 dB above the average of its neighbors to 8.82 dB above it. On G♯6, the decay came closer to its neighbors while the attack moved further away.

We rendered one excerpt from each of 1,161 performances with both models. The selected measure moved in the intended direction in 1,075 excerpts. Resonance from earlier notes can change the result. The listening room opens on model 1759 and lets you replay the same four seconds with either voicing.

[Listening room (owner only)](https://nocturne-lab-piano-11.orangefly131.chatgpt.site/) · [Measurements and follow-up tests](instruments/piano/live-wasm/study/timbre1759/README.md)

### VST3 size and processing time

The Nocturne Concert 0.3.0 VST3 prototype defaults to model 1761. Models 1750 and 1759 remain available. The unpacked plugin measures 1.44 MB on Windows x64, 2.89 MB for the universal macOS build and 1.55 MB on Linux x64. We verified stereo output in a Linux x64 test host. The plugin reports 12 ms of latency at 48 kHz. Even six-note chords sometimes exceeded the processing deadline on the shared machine. Testing in a DAW with an audio device is still pending.

[Build sizes and test coverage](instruments/piano/nocturne-concert/DESIGN.md) · [Processing time and memory](docs/PERFORMANCE.md#concert-1761)

### Where you listen matters

We routed the same C6 strike to the direct output, three audience positions and a microphone pair. In a simulated 16 × 22 m hall, the first sound reached the front, middle and back seats about 19, 29 and 39 ms after the key press. The listening room also lets you move left or right, solo a microphone and adjust each channel’s stereo pan.

[Listener model and C6 measurements](instruments/piano/live-wasm/study/listening1758/README.md)

### When a strong strike sounds faint

We examined 6.18 million keystrokes in 1,161 MAESTRO performances spanning nine years. In one case, a weak note-on arrived about 2.6 milliseconds after a strong one on the same key and almost erased the first strike. For recorded MIDI, the engine now keeps the stronger strike when two commands arrive during one hammer flight. Live playing is unchanged.

In a comparison using one excerpt from each performance, early releases cancelled 1,342 strikes in the old engine and none in the revised engine.

[Results by year](instruments/piano/live-wasm/study/corpus1754/results.md) · [Method and reproduction](instruments/piano/live-wasm/study/corpus1754/README.md)

### Shaping treble attacks and repeated notes separately

Near D♯6, model 1750 reduces a resonance excited by the hammer. An octave higher, it softens the initial surge of the direct sound. Across 88 keys and four test conditions, the largest level change relative to model 1531 between 180 and 450 ms after key-down was 0.21 dB.

On repeated notes, the model briefly increases string losses when the two strikes are likely to reinforce each other. We grouped medium-velocity repeats in a performance of *La Campanella* by estimated phase. The gap between the groups’ median levels near the fundamental fell from 7.62 to 5.78 dB on D♯6 and from 6.36 to 4.23 dB on D♯7. Some intervals still produce a deeper dip.

[Compare the models (owner only)](https://nocturne-lab-piano-11.orangefly131.chatgpt.site/?model=1750&note=87&strike=medium) · [Measurements for all 88 keys](instruments/piano/live-wasm/study/action1750/results.md) · [Key materials and clearance tests](instruments/piano/live-wasm/study/action1750/README.md)

### Why repeated treble notes can stand out

At a constant velocity, the fourth strike on D♯7 was 5.43 dB louder than the first at 180 ms intervals. Extending each interval by about 0.21 ms made it 3.60 dB quieter than the first. At a fundamental near 2,489 Hz, that small change alters how each strike overlaps the preceding vibration. On D♯6, a separate resonance driven by hammer impact also affected the upper spectrum.

[Repeated notes and the limits of the keyboard model](instruments/piano/live-wasm/study/metal1532/README.md) · [Interval plot](instruments/piano/live-wasm/study/metal1532/phase.svg)

### Aligning the fundamentals with equal temperament

Model 1531 supports A4 at 440 or 442 Hz. The strings for each key and the auxiliary vibrations near the fundamental share a tuning target. The bridge feeds less energy back into the fundamental. Higher partials retain the effects of string stiffness.

For medium strikes across all 88 keys at A4 = 440 Hz, the median absolute deviation of the peak near the fundamental fell from 2.825 to 0.034 cents. The decay also changed. On C♯6, the level from 180 to 450 milliseconds after the strike rose by about 6.7 dB.

[Compare 1527 and 1531 (restricted access)](https://nocturne-lab-piano-11.orangefly131.chatgpt.site/?model=1531&note=69&strike=medium) · [Pitch and decay by key](instruments/piano/live-wasm/study/pitch1531/keys.md) · [Methods](instruments/piano/live-wasm/study/pitch1531/README.md)

### Tuning and attack across all 88 keys

With A4 set to 440 Hz, model 1527 produced a spectral peak at 440.03 Hz. After aligning A4, the model was a median 7.8 cents higher than one recorded grand across 11 keys from C2 to B2. From C3 through B5, the median difference in each octave was within 0.4 cents of zero. From C6 upward, the first 30 milliseconds stood out more as the following sound grew quieter.

[Key-by-key results](instruments/piano/live-wasm/study/pitch1530/keys.md) · [Tuning chart and methods](instruments/piano/live-wasm/study/pitch1530/README.md)

### Voicing a key from its neighbours

G♯5 still stood out in listening tests after model 1524 moved closer to the reference recording. For model 1527 we used the simulated output of G5 and A5 to calculate a target for G♯5. We then solved for a second-partial radiation gain and a bridge weight. At four velocities held out of calibration, the mean absolute deviation of the second partial from the midpoint of its neighbours fell from 7.87 to 0.28 dB. The initial sound level became slightly less even. Only G♯5 uses this correction.

[Compare 1524 and 1527 (restricted access)](https://nocturne-lab-piano-11.orangefly131.chatgpt.site/?model=1527&note=80&strike=medium) · [Equations and results for experiments 1525–1527](instruments/piano/live-wasm/study/continuity1527/README.md)

### The jump in brightness between G5 and G♯5

A listener noticed a sudden change exactly where model 1518 stopped adjusting high-frequency coupling at the bridge. At medium velocity, the ratio of upper to lower band energy rose by 28.66 dB from G5 to G♯5. The recording showed a rise of 14.76 dB. Model 1524 spreads the transition across several keys, bringing the rise to 12.13 dB. Across three velocities, the mean absolute error in changes between adjacent keys from F♯5 to A5 fell from 7.55 to 2.26 dB. At medium velocity, brightness still falls too little from G♯5 to A5.

![Band ratios at medium velocity. Shading marks G5 and G♯5. Dark blue shows the recording, orange shows 1518 and green shows 1524.](instruments/piano/live-wasm/study/treble1524/boundary.svg)

Short, percussive attacks stood out around C6. We softened the initial response at C6 and increased direct radiation of the second partial at C♯6. Decay errors across C6–G6 barely changed. Model 1524 remains an experimental option.

[Compare 1518 and 1524 (restricted access)](https://nocturne-lab-piano-11.orangefly131.chatgpt.site/?model=1524&note=84&strike=medium) · [Experiments 1519–1524 and methods](instruments/piano/live-wasm/study/treble1524/README.md)

### Why does F♯5 fade so quickly?

Even with the key held, a medium F♯5 lost much of its sound after about two seconds in model 1512. For F5 through G5, model 1518 narrows the spacing of a pair of strings and reduces damping of the fundamental while preserving the mean pitch of all three strings. At 1.9 seconds the level rose from −34.3 to −26.3 dB relative to the first window. The recording measured −21.4 dB. Its earlier swell near 0.7 seconds remains difficult to reproduce.

![Relative level of a held F♯5 at velocity 76. The recording is in dark blue, model 1512 in orange and 1518 in green.](instruments/piano/live-wasm/study/registers1518/comparison.svg)

We tested 35 keys from B2 to A5 at three velocities. Adjusting the coupling between strings and bridge reduced the mean absolute error in the high-frequency energy ratio from 8.90 to 5.24 dB across C4–A♯4. Across D5–G5, partials 5–7 moved closer to the recording while partials 8–10 moved further away. At C3, the fundamental peaked near 131 Hz in both the recording and the model. We boosted the second partial to strengthen the pitch cue. The high-frequency ratio error grew across C3–F♯3, so 1518 remains an experimental option.

[Compare 1512 and 1518 (restricted access)](https://nocturne-lab-piano-11.orangefly131.chatgpt.site/?model=1518&note=78&strike=medium) · [Experiments 1513–1518 and methods](instruments/piano/live-wasm/study/registers1518/README.md)

### The decay and upper partials of C5

On a medium strike, the fundamental of C5 fades and then swells again. The first dip occurred 525 ms after onset in the recording and 1,475 ms in model 1500. Model 1512 brought it to 575 ms by changing the frequency separation and the distribution of the hammer impulse while preserving the geometric mean pitch of the three strings.

The upper partials also stood out too strongly. Reducing the coupling between the strings and the bridge at higher frequencies brought the mean absolute error of partials 5–7 relative to the fundamental down from 24.08 to 8.52 dB across B4, C5 and C♯5 at three strike strengths. The third partial of a loud C5 is still weak, and B4 lacks the distinct dip heard in the reference. Model 1512 remains a listening candidate.

![Fundamental over time and relative partial levels for a medium C5. The recording is in dark blue, model 1500 in orange and 1512 in green.](instruments/piano/live-wasm/study/c5_voice/comparison.svg)

[Compare in the listening room (restricted access)](https://nocturne-lab-piano-11.orangefly131.chatgpt.site/?model=1512&note=72&strike=medium) · [Experiments 1506–1512](instruments/piano/live-wasm/study/c5_voice/README.md) · [Earlier unison tests](instruments/piano/live-wasm/study/c5/README.md) · [Energy transfer through the bridge](instruments/piano/live-wasm/study/bridge_p1/README.md)

### Balancing the keyboard from the bass to the top octave

Model 1500 adjusts how much sound radiates directly from the wound strings around E1. It also lets the fundamental of a softly struck treble note ring longer. We tested all 88 keys at three velocities. Across the 255 combinations with usable recordings, mean absolute error fell from 6.11 to 4.42 dB for relative level and from 4.13 to 3.62 dB for the remaining level around one second after onset.

![Mean absolute errors by register for models 1400 and 1500. Shorter bars indicate a closer match.](instruments/piano/live-wasm/study/scale1500/comparison.svg)

On soft strikes from A6 to C8, the tail came closer to the recordings on all 16 keys, while the overtone ratio moved further away on 12. The owner can compare both models in the private listening room.

[Experiments 1411–1500](instruments/piano/live-wasm/study/scale1500/README.md) · [Bass and treble at three velocities](https://nocturne-lab-piano-11.orangefly131.chatgpt.site/?model=1500&song=extremes) · [Chromatic scale across all 88 keys](https://nocturne-lab-piano-11.orangefly131.chatgpt.site/?model=1500&song=scale88)

### How much of the wound string should reach the listener?

For a loud E1, halving the direct contribution from the winding reduced the error in the energy ratio of partials 5–8 to partials 2–4 from 5.34 to 0.92 dB. Removing that contribution increased the error to 8.07 dB. For a soft strike, retaining 75% gave the closest match.

[Model 1410](https://nocturne-lab-piano-11.orangefly131.chatgpt.site/?model=1410&strike=bright) varies that contribution with strike velocity on E1 alone. The relative level in the first 20 ms of the loud strike moved about 0.90 dB further from the recording, so we kept model 1400 as the default at that stage. [Experiments 1401–1410 and key release measurements](instruments/piano/live-wasm/study/ablation/README.md)

### What makes a soft D6 fade too soon?

On a softly played D6, the sound level about a second after the strike fell 16.72 dB further than in the recording. We varied twelve properties of the simulated instrument, one at a time. Changing the hammer mass by ±8% shifted the initial overtone ratio by 2.21 dB between the two settings, yet changed the relative level after a second by just 0.005 dB. The bridge coupling had a much stronger effect on the decay.

Model 1400 moves the D6 strike point from 16.05 to 17.18 mm along the string and adjusts how quickly the three strings drift out of phase. The soundboard dimensions stay the same. We also adjusted the second partial on selected treble keys according to strike velocity.

| Mean absolute error against recorded notes | 1300 | 1400 |
|---|---:|---:|
| Relative level of soft D6 around 1 second, one observation | 16.72 dB | 6.71 dB |
| Initial overtone ratio from F5 to C8, 95 observations | 4.86 dB | 4.45 dB |
| Fundamental decay of soft treble notes, 386 windows at least 10 dB above the estimated noise floor | 5.39 dB | 5.29 dB |
| D6 fundamental from 1 second onward, 33 windows across three velocities | 4.45 dB | 5.16 dB |

The total level of a soft D6 came closer to the recording even as the later decay of its fundamental moved further away. For the initial treble ratio, 41 observations improved, 25 worsened and 29 were unchanged. The same recordings informed tuning and evaluation. A listening test and a second instrument are still needed.

In a repeated 88-key test, skipping zero-force calculations after the hammer left the strings reduced the median attack peak from 2.36 to 2.02 ms. The two builds of model 1400 produced identical samples in all 35 paired runs. The 99th percentile still exceeded the 2.67 ms processing budget.

[Experiments 1301–1400](instruments/piano/live-wasm/study/material/README.md) · [String dimensions](instruments/piano/live-wasm/study/phase/scale.svg) · [Sensitivity to design changes](instruments/piano/live-wasm/study/material/sensitivity.csv) · [Chord measurements](instruments/piano/live-wasm/study/material/chord_summary.csv)

## Run the tests

The physical model tests require Rust 1.85 or later and Cargo. They run without any piano recordings. Run the following command from the repository root.

```sh
cargo test --locked --offline --all-features --release \
  --manifest-path instruments/piano/physics/Cargo.toml \
  --lib --test regression --test response
```

For the browser engine, see the [WebAssembly build and verification guide](instruments/piano/live-wasm/README.md). If you have sccache installed, set `RUSTC_WRAPPER=sccache` to reuse compilation results across builds.

The listening room requires access. Compare models 1300 and 1400 with [a treble chord](https://nocturne-lab-piano-11.orangefly131.chatgpt.site/?model=1400), [a loud D6](https://nocturne-lab-piano-11.orangefly131.chatgpt.site/?model=1400&strike=bright) or [a soft D6](https://nocturne-lab-piano-11.orangefly131.chatgpt.site/?model=1400&strike=soft), or [run the 88-key stress test](https://nocturne-lab-piano-11.orangefly131.chatgpt.site/?model=1400&listen=duet&live=burst).

## Code and documentation

| Area | Contents |
|---|---|
| [Bowed violin](instruments/violin) | Bow friction, stopped strings, body resonances and test strokes |
| [Piano physics](instruments/piano/physics) | Interactions between strings, hammers, bridge, soundboard, and pedals |
| [WebAssembly engine](instruments/piano/live-wasm) · [MIDI](instruments/piano/midi-mixer) | Real-time performance and rendering in blocks |
| [Microphones](shared/microphones) · [Placement examples](shared/microphones/PLACEMENTS.md) | Polar patterns, proximity effect, propagation delay, and 54 setups for 25 types of sound source |
| [Human acoustics](shared/human-acoustics) | Reflection, occlusion, and absorption by performers and listeners |
| [Early experiments](docs/PIANO.md) · [Plugin prototypes](instruments/piano/nocturne-lab) | Unison strings, sympathetic resonance, and CLAP and VST3 prototypes built with VOLUND |

## License

HLJOMR is open source under the [Apache License 2.0](LICENSE). Unless otherwise indicated, this license covers the original code, documentation and measurements in this repository. See [NOTICE](NOTICE) for attribution when redistributing the project.

The bundled VOLUND framework, third-party code and fonts retain their [respective licenses and notices](instruments/piano/licenses). The repository excludes external recordings and MIDI datasets used in research, as well as compiled plugins.

[Development guidelines](AGENTS.md) · [Research history](docs/HANDOFF.md) · [Microphone IP review](shared/microphones/RIGHTS.md)
