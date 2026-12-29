# HLJOMR

[日本語](README.md) · English

HLJOMR is a research project exploring how musical instruments produce sound. The name comes from the Old Norse [hljómr](https://oldnorsedictionary.com/home/word/hljomr), meaning sound or melody. Its first instrument, **Nocturne Lab**, is an 88-key grand piano built in Rust.

When a hammer strikes a string, vibration travels through the bridge to the soundboard. The soundboard can set other strings in motion, even when their keys are untouched. Nocturne Lab simulates this interaction and explores how microphone position and the player's posture affect what a listener hears. Recordings of a real piano serve as references for evaluating the synthesized sound.

[Experiment index](instruments/piano/live-wasm/study/README.md) · [Measurements for all 88 keys](instruments/piano/live-wasm/study/phase/keys.csv) · [Real-time performance](docs/PERFORMANCE.md)

The research notes and technical guides linked below are in Japanese. The measurement tables use English column names.

## Research findings

### Why a high D fades and returns

The three strings of D6 share a bridge. Even while the strings keep moving, their forces can cancel at the bridge. In model 1200, two simulated string motions at the second partial were almost exactly out of phase 200 ms into a loud D6. Model 1300 changes the frequency separation of the fundamental and the second partial independently. It also increases damping of the fundamental.

[The string scale](instruments/piano/live-wasm/study/phase/scale.svg) shows the assumed lengths of all 226 strings and the hammer strike position on D6. These dimensions describe the simulation. A measured instrument would be needed to check them.

| Absolute error against recorded notes | Model 1200 | Model 1300 |
|---|---:|---:|
| Fundamental decay of D6, mean over three velocities and 19 time windows | 6.74 dB | 4.64 dB |
| Overtone ratio of a loud D6, 200–360 ms | 15.19 dB | 4.98 dB |
| Overtone ratio of a loud D6, 440–600 ms | 2.88 dB | 9.58 dB |
| Initial overtone ratio across F5–C8, 95 cases | 4.83 dB | 4.86 dB |
| Overall level at 880–1040 ms relative to the attack, F5–C8 | 6.00 dB | 6.23 dB |

The dip in D6 now comes closer to the recording, though a soft D6 fades too quickly. We tested all 88 keys at three velocities and scored 255 usable cases from the piano used for calibration. In a D major chord, the energy around D6 rebounds while the whole chord continues to fade. This pattern persisted at three microphone positions. We still need matching chord recordings and listening tests.

An optimization for repeated strikes on all 88 keys preserved every output sample but missed more deadlines. We kept the previous processing method in the listening room.

[Experiments 1201–1300](instruments/piano/live-wasm/study/phase/README.md) · [Chord measurements](instruments/piano/live-wasm/study/phase/chords.csv) · [Frame and string supports](instruments/piano/live-wasm/study/frame/README.md) · [Recording selection](instruments/piano/live-wasm/study/reduction/BALANCE.md)

## Run the tests

The physical model tests require Rust 1.85 or later and Cargo. They run without any piano recordings. Run the following command from the repository root.

```sh
cargo test --locked --offline --all-features --release \
  --manifest-path instruments/piano/physics/Cargo.toml \
  --lib --test regression --test response
```

For the browser engine, see the [WebAssembly build and verification guide](instruments/piano/live-wasm/README.md). If you have sccache installed, set `RUSTC_WRAPPER=sccache` to reuse compilation results across builds.

The listening room requires access. Compare models 1200 and 1300 with [a treble chord](https://nocturne-lab-piano-11.orangefly131.chatgpt.site/?model=1300), [a loud D6](https://nocturne-lab-piano-11.orangefly131.chatgpt.site/?model=1300&strike=bright) or [a soft D6](https://nocturne-lab-piano-11.orangefly131.chatgpt.site/?model=1300&strike=soft), or [run the 88-key stress test](https://nocturne-lab-piano-11.orangefly131.chatgpt.site/?model=1300&listen=duet&live=burst).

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
