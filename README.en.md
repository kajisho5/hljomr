# HLJOMR

[日本語](README.md) · English

HLJOMR is a research project exploring how musical instruments produce sound. The name comes from the Old Norse [hljómr](https://oldnorsedictionary.com/home/word/hljomr), meaning sound or melody. Its first instrument, **Nocturne Lab**, is an 88-key grand piano built in Rust.

When a hammer strikes a string, vibration travels through the bridge to the soundboard. The soundboard can set other strings in motion, even when their keys are untouched. Nocturne Lab simulates this interaction and explores how microphone position and the player's posture affect what a listener hears. Recordings of a real piano serve as references for evaluating the synthesized sound.

[Experiment index](instruments/piano/live-wasm/study/README.md) · [Measurements for all 88 keys](instruments/piano/live-wasm/study/decay/keys.csv) · [Real-time performance](docs/PERFORMANCE.md)

The research notes and technical guides linked below are in Japanese. The measurement tables use English column names.

## Research findings

### How differently can two adjacent notes decay?

In a recording of a grand piano struck hard, the fundamental of G6 still rings clearly after one second, while G♯6 has faded. Model 900 had the order reversed. Model 1000 adjusts the tuning spread and damping of the strings that share a key. It also changes how long the third string rings after a soft strike.

| Fundamental about one second after a hard strike | Recording | Model 900 | Model 1000 |
|---|---:|---:|---:|
| G6 | −13.49 dB | −26.92 dB | −15.28 dB |
| G♯6 | −34.96 dB | −24.57 dB | −30.23 dB |

The levels cover 880–1,040 ms after the strike, relative to the first 20–180 ms of each note. Across both keys, three velocities, and 19 time windows extending to 2.36 seconds, mean absolute error fell from **5.88 dB to 3.87 dB**. Soft strikes on G6 still ring too long toward the end.

### Treble harmonics and the full keyboard

We adjusted the contribution of the second and higher partials to the radiated sound by register and strike velocity. The table shows mean absolute errors. Lower values indicate a closer match to the recordings.

| Measurement | Cases | Model 900 | Model 1000 |
|---|---:|---:|---:|
| Harmonic ratio in the treble (F5–C8) | 95 | 6.40 dB | 5.90 dB |
| Harmonic ratio in the highest register (B6–C8) | 41 | 7.91 dB | 7.18 dB |
| Harmonic ratio across the keyboard | 255 | 5.36 dB | 5.18 dB |
| Relative level about one second after the strike across the keyboard | 255 | 4.28 dB | 4.17 dB |

Of 88 keys at three velocities, nine cases were excluded because of missing recordings, duplicates, or uncertain pitch. Harmonic ratio error fell in 58 treble cases, rose in 32, and stayed the same at the reported precision in five. The recordings also informed the tuning of the model. Listening tests and validation on a second piano are still pending.

[Methods and results for experiments 907–1000](instruments/piano/live-wasm/study/decay/README.md) · [Note comparisons](instruments/piano/live-wasm/study/decay/focus.csv) · [Recording selection](instruments/piano/live-wasm/study/reduction/BALANCE.md)

### Repeated strikes on all 88 keys

During free vibration, the engine reuses data arranged in groups of four keys across consecutive audio blocks. Every output sample matched the original calculation. Over six runs at 48 kHz with 128-sample blocks, the median of the mean processing times fell from 0.659 ms to 0.643 ms. The number of blocks exceeding the 2.67 ms deadline rose from 97 to 102 out of 9,000. Performance on physical audio devices remains unverified. In a [second test with 25 combinations of strike velocity and timing](instruments/piano/live-wasm/study/decay/speed.csv), 14 cases ran faster, but the overall average was nearly unchanged at 0.687 ms before and 0.689 ms after the change.

We also struck all 88 keys together 270 times using a virtual audio output. The two- and four-microphone duet setups each played 23,760 notes without interpolation or gaps in playback.

## Run the tests

The physical model tests require Rust 1.85 or later and Cargo. They run without any piano recordings. Run the following command from the repository root.

```sh
cargo test --locked --offline --all-features --release \
  --manifest-path instruments/piano/physics/Cargo.toml \
  --lib --test regression --test response
```

For the browser engine, see the [WebAssembly build and verification guide](instruments/piano/live-wasm/README.md). If you have sccache installed, set `RUSTC_WRAPPER=sccache` to reuse compilation results across builds.

The listening room requires access. Authorized users can [compare models 900 and 1000](https://nocturne-lab-piano-11.orangefly131.chatgpt.site/?model=1000) or [run the 88-key stress test](https://nocturne-lab-piano-11.orangefly131.chatgpt.site/?model=1000&listen=duet&live=burst).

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
