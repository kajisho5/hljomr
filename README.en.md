# HLJOMR

[日本語](README.md) · English

HLJOMR is a research project exploring how musical instruments produce sound. The name comes from the Old Norse [hljómr](https://oldnorsedictionary.com/home/word/hljomr), meaning sound or melody. Its first instrument, **Nocturne Lab**, is an 88-key grand piano built in Rust.

When a hammer strikes a string, vibration travels through the bridge to the soundboard. The soundboard can set other strings in motion, even when their keys are untouched. Nocturne Lab simulates this interaction and explores how microphone position and the player's posture affect what a listener hears. Recordings of a real piano serve as references for evaluating the synthesized sound.

[Experiment index](instruments/piano/live-wasm/study/README.md) · [Measurements for all 88 keys](instruments/piano/live-wasm/study/soft/keys.csv) · [Real-time performance](docs/PERFORMANCE.md)

The research notes and technical guides linked below are in Japanese. The measurement tables use English column names.

## Research findings

### How does a softly struck note fade?

On a soft G6, model 1000 came close to the recorded level after one second, then rang too long. Model 1100 lets the third string of the three-string unison decay faster on soft strikes. The fundamental came closer to the recording in all 11 windows starting at or after one second.

To study the metallic edge of treble notes, we measured the overtones at the attack and again as the sound faded. Increasing losses across all higher partials softened the attack but thinned the sustain. On selected keys, we now let the third partial ring longer.

| Mean absolute error against the recording | Model 1000 | Model 1100 |
|---|---:|---:|
| Soft G6, fundamental from one second onward | 5.07 dB | 2.84 dB |
| Soft F5–C8, decay of the fundamental | 8.33 dB | 7.74 dB |
| F5–C8, overtone ratio across three dynamics | 5.90 dB | 5.20 dB |
| Full keyboard, overtone ratio across three dynamics | 5.18 dB | 4.92 dB |

Lower values indicate a closer match. We tracked soft notes across 32 keys in 19 windows per key, ending 2.36 seconds after onset. In the 386 windows where the recorded fundamental exceeded the background by at least 10 dB, the error fell from 6.16 dB to 5.43 dB.

We measured all 88 keys at three velocities. Excluding nine missing, duplicate or pitch-ambiguous recordings left 255 comparisons. Of 95 treble cases, 66 improved on the overtone ratio, 23 worsened and six were unchanged. The same piano recordings informed the adjustments and the evaluation. Listening tests for perceived harshness and validation on another piano are still needed.

[Methods and results for experiments 1001–1100](instruments/piano/live-wasm/study/soft/README.md) · [String termination and resonance](instruments/piano/live-wasm/study/soft/BOUNDARIES.md) · [Earlier G6 and G♯6 study](instruments/piano/live-wasm/study/decay/README.md) · [Recording selection](instruments/piano/live-wasm/study/reduction/BALANCE.md)

### Repeated strikes on all 88 keys

The engine stores each string position once and adjusts the amount of work per audio callback during hammer contact. With model 1100 on both sides of the optimization, the output matched sample for sample.

We ran ten paired trials at 48 kHz in blocks of 128 samples. For each block position following a strike, we estimated the typical processing time. The median of the peaks across these positions fell from 2.16 ms to 2.05 ms. The number of blocks exceeding the 2.67 ms deadline rose from 422 to 481 out of 15,000. In [25 additional tests with different velocities and intervals](instruments/piano/live-wasm/study/soft/speed.csv), misses fell from 97 to 71 out of 10,000. Performance on physical audio hardware remains unverified.

With a virtual audio device, 270 strikes on all 88 keys produced 23,760 notes per run with no interpolation or gaps in either the two- or four-microphone setup. The four-microphone run took 35.95 seconds for 36 seconds of audio in isolation and 64.66 seconds while a separate full-keyboard analysis was running.

## Run the tests

The physical model tests require Rust 1.85 or later and Cargo. They run without any piano recordings. Run the following command from the repository root.

```sh
cargo test --locked --offline --all-features --release \
  --manifest-path instruments/piano/physics/Cargo.toml \
  --lib --test regression --test response
```

For the browser engine, see the [WebAssembly build and verification guide](instruments/piano/live-wasm/README.md). If you have sccache installed, set `RUSTC_WRAPPER=sccache` to reuse compilation results across builds.

The listening room requires access. Compare models 1000 and 1100 with [a soft G6](https://nocturne-lab-piano-11.orangefly131.chatgpt.site/?model=1100) or [a loud D6](https://nocturne-lab-piano-11.orangefly131.chatgpt.site/?model=1100&strike=bright), or [run the 88-key stress test](https://nocturne-lab-piano-11.orangefly131.chatgpt.site/?model=1100&listen=duet&live=burst).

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
