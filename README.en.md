# HLJOMR

[日本語](README.md) · English

HLJOMR is a research project exploring how musical instruments produce sound. The name comes from the Old Norse [hljómr](https://oldnorsedictionary.com/home/word/hljomr), meaning sound or melody. Its first instrument, **Nocturne Lab**, is an 88-key grand piano built in Rust.

When a hammer strikes a string, vibration travels through the bridge to the soundboard. The soundboard can set other strings in motion, even when their keys are untouched. Nocturne Lab simulates this interaction and explores how microphone position and the player's posture affect what a listener hears. Recordings of a real piano serve as references for evaluating the synthesized sound.

[Experiment index](instruments/piano/live-wasm/study/README.md) · [Measurements for all 88 keys](instruments/piano/live-wasm/study/paths/keys.csv) · [Real-time performance](docs/PERFORMANCE.md)

The research notes and technical guides linked below are in Japanese. The measurement tables use English column names.

## Research findings

### Does reducing direct string sound help?

Halving the contribution from the windings of bass strings brought some of the lowest notes closer to the recordings. Across 40 bass test cases, however, the mean absolute error in the harmonic ratio rose from **3.02 dB to 4.65 dB**. Model 900 varies string damping, tuning differences between strings on the same key, and sound radiation from the soundboard and case by register.

We compared both versions of the model with the same set of isolated piano notes. Testing 88 keys at three velocities gave 264 cases. We excluded nine cases because of missing recordings, duplicates, or uncertain pitch. The table shows mean absolute errors. Lower values indicate a closer match to the recordings.

| Measurement | Model 801 | Model 900 |
|---|---:|---:|
| Harmonic ratio across the keyboard | 5.42 dB | 5.36 dB |
| Relative level about one second after the strike | 4.64 dB | 4.28 dB |
| Harmonic ratio in the highest register (B6–C8) | 7.82 dB | 7.91 dB |

The decay matched the recordings more closely overall, but the harmonic ratio in the highest register remained a challenge. For hard strikes on G6 and G♯6, the model and the recordings disagree on which note rings longer. Listening tests and validation on a second piano are still pending.

[Methods and results](instruments/piano/live-wasm/study/paths/README.md) · [Wound strings and background noise](instruments/piano/live-wasm/study/paths/REVIEW.md) · [Recording selection](instruments/piano/live-wasm/study/reduction/BALANCE.md)

### Repeated strikes on all 88 keys

We struck all 88 keys together 270 times for a total of 23,760 notes. The virtual audio output completed both the two- and four-microphone duet tests without interpolation or gaps in playback. In a separate timing test, 130 of 4,500 blocks exceeded the 2.67 ms budget for 128 samples at 48 kHz. Performance on physical audio devices remains unverified.

## Run the tests

The physical model tests require Rust 1.85 or later and Cargo. They run without any piano recordings. Run the following command from the repository root.

```sh
cargo test --locked --offline --all-features --release \
  --manifest-path instruments/piano/physics/Cargo.toml \
  --lib --test regression --test response
```

For the browser engine, see the [WebAssembly build and verification guide](instruments/piano/live-wasm/README.md). If you have sccache installed, set `RUSTC_WRAPPER=sccache` to reuse compilation results across builds.

The listening room requires access. Authorized users can [compare models 801 and 900](https://nocturne-lab-piano-11.orangefly131.chatgpt.site/?model=900) or [run the 88-key stress test](https://nocturne-lab-piano-11.orangefly131.chatgpt.site/?model=900&listen=duet&live=burst).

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
