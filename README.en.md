# HLJOMR

[日本語](README.md) · English

HLJOMR is a research project exploring how musical instruments produce sound. The name comes from the Old Norse [hljómr](https://oldnorsedictionary.com/home/word/hljomr), meaning sound or melody. Its first instrument, **Nocturne Lab**, is an 88-key grand piano built in Rust.

When a hammer strikes a string, vibration travels through the bridge to the soundboard. The soundboard can set other strings in motion, even when their keys are untouched. Nocturne Lab simulates this interaction and explores how microphone position and the player's posture affect what a listener hears. Recordings of a real piano serve as references for evaluating the synthesized sound.

[Experiment index](instruments/piano/live-wasm/study/README.md) · [Measurements for all 88 keys](instruments/piano/live-wasm/study/frame/keys.csv) · [Real-time performance](docs/PERFORMANCE.md)

The research notes and technical guides linked below are in Japanese. The measurement tables use English column names.

## Research findings

### How the frame affects a chord

Model 1200 connects the strings to a shared vibrating frame. The agraffes guide the lower strings, and the capo bar defines the speaking length of the treble strings. Both supports respond to string forces and feed motion back into the strings alongside the soundboard. We also adjusted how the hammer excites the second partial and how the bridge transmits it.

We played eight chords at three velocities, then compared each chord with the sum of its notes played separately. In the last measurement window, the level of that difference changed by just 0.11 dB on average between models. The frame's contribution was small. We still need recordings of matching chords to judge realism.

### The metallic edge of treble notes

| Mean absolute error against recorded notes | Model 1100 | Model 1200 |
|---|---:|---:|
| Overtone ratio at the start of a loud D6 | 7.63 dB | 5.05 dB |
| Overtone ratio across F5–C8 | 5.20 dB | 4.83 dB |
| Overtone ratio across the keyboard | 4.92 dB | 4.78 dB |
| Fundamental decay of soft notes across F5–C8 | 7.74 dB | 7.66 dB |

We tested all 88 keys at three velocities. The comparison uses 255 usable recordings from the same piano used for calibration. The treble ratio came closer to the recording in 46 of 95 cases, moved farther away in 47 and tied in two. The largest increase in error was 0.24 dB. The average fell because the improvements were larger. In a separate window starting 200 ms after onset, a loud D6 lost too much overtone energy. These measures only capture part of what listeners hear.

[Methods and results for experiments 1101–1200](instruments/piano/live-wasm/study/frame/README.md) · [Chord measurements](instruments/piano/live-wasm/study/frame/chords.csv) · [Earlier work on soft notes](instruments/piano/live-wasm/study/soft/README.md) · [Recording selection](instruments/piano/live-wasm/study/reduction/BALANCE.md)

### Repeated strikes on all 88 keys

The engine skips redundant damper calculations while a key is held and the damper is fully raised. Output matched sample for sample in all 35 paired tests. At 48 kHz, 128-sample blocks exceeded their 2.67 ms deadline 82 times in 10,000 blocks across varied velocities and intervals, down from 136. At a fixed velocity and interval, misses rose from 159 to 166 in 15,000 blocks.

With virtual audio output, both the two- and four-microphone setups played all 23,760 notes without gaps or interpolation. We have yet to verify performance on physical audio devices.

## Run the tests

The physical model tests require Rust 1.85 or later and Cargo. They run without any piano recordings. Run the following command from the repository root.

```sh
cargo test --locked --offline --all-features --release \
  --manifest-path instruments/piano/physics/Cargo.toml \
  --lib --test regression --test response
```

For the browser engine, see the [WebAssembly build and verification guide](instruments/piano/live-wasm/README.md). If you have sccache installed, set `RUSTC_WRAPPER=sccache` to reuse compilation results across builds.

The listening room requires access. Compare models 1100 and 1200 with [a treble chord](https://nocturne-lab-piano-11.orangefly131.chatgpt.site/?model=1200), [a loud D6](https://nocturne-lab-piano-11.orangefly131.chatgpt.site/?model=1200&strike=bright) or [a soft G6](https://nocturne-lab-piano-11.orangefly131.chatgpt.site/?model=1200&strike=soft), or [run the 88-key stress test](https://nocturne-lab-piano-11.orangefly131.chatgpt.site/?model=1200&listen=duet&live=burst).

## Code and documentation

| Area | Contents |
|---|---|
| [Piano physics](instruments/piano/physics) | Interactions between strings, hammers, bridge, soundboard, and pedals |
| [WebAssembly engine](instruments/piano/live-wasm) · [MIDI](instruments/piano/midi-mixer) | Real-time performance and rendering in blocks |
| [Microphones](shared/microphones) · [Placement examples](shared/microphones/PLACEMENTS.md) | Polar patterns, proximity effect, propagation delay, and 54 setups for 25 types of sound source |
| [Human acoustics](shared/human-acoustics) | Reflection, occlusion, and absorption by performers and listeners |
| [Early experiments](docs/PIANO.md) · [Plugin prototypes](instruments/piano/nocturne-lab) | Unison strings, sympathetic resonance, and CLAP and VST3 prototypes built with VOLUND |

The public repository contains research code and measurement data. Original recordings and compiled binaries are excluded. Product distribution terms are still under review. Third-party code and assets remain subject to their [respective licenses](instruments/piano/licenses).

[Development guidelines](AGENTS.md) · [Research history](docs/HANDOFF.md) · [Microphone IP review](shared/microphones/RIGHTS.md)
