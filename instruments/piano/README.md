# Grand piano

[HLJOMR](../../README.md) · [English research notes](../../README.en.md) · [日本語](../../docs/PIANO-NOTES.ja.md)

When a piano hammer hits a string, the vibration travels through the bridge to the soundboard. Other strings can start to ring even when nobody touches their keys. This project studies how those interactions change the sound of a note, a chord and the silence after you release the keys.

## Choose a version

- [Nocturne Response 0.1.0](https://github.com/kajisho5/hljomr/releases/tag/nocturne-response-v0.1.0) is the public VST3 and CLAP release, with AU on macOS. [Cite this version](https://doi.org/10.5281/zenodo.25822864).
- [Response 0.2.0](nocturne-response/) is a research build that shares the same plugin IDs. Use a separate test environment. Runway signed and notarized a specific [Mac build](nocturne-response/MAC-SIGNING.md).
- [Grand](grand-experiment/) is an offline piano experiment. See the [experiment guide](../../docs/disclosure/I-067/) for the source and measurements behind each result.
- [Keisan Grand](keisan-grand/) is a separate design calculated from strings, hammers and a soundboard. It is a research build without a release. [Study I-076](../../docs/disclosure/I-076/) explains the model, its measurements and what still differs from a recorded piano.

## Compare hammer felt

The [felt experiment](../../docs/disclosure/I-059/#grand-piano) compares the same strike with and without rate-dependent compression loss. The default keyboard is unchanged.

## Listen to the sustain pedal

The research renderer plays the same short sequence twice, first with the dampers in place and then with the sustain pedal down. Listen to what keeps ringing after the keys come up.

Run the following from `instruments/piano` with Rust, Cargo and FFmpeg installed on macOS or Linux. Use a fresh output filename. The renderer writes raw mono audio and replaces any existing file with the same name.

```sh
cargo run --offline --locked --release --manifest-path physics/Cargo.toml -- keys /tmp/hljomr-pedal-demo.f64
ffplay -nodisp -autoexit -f f64le -ar 48000 -i /tmp/hljomr-pedal-demo.f64
```

The example uses the research keyboard. The live engine and plugin prototypes have their own settings and may sound different. Keep generated audio outside commits.

## Explore the project

- [Piano physics](physics/src/lib.rs) models strings, hammers, dampers and the soundboard.
- [Nocturne Live](live-wasm/) is the browser audio engine. The listening room interface is maintained separately.
- [Nocturne Lab](nocturne-lab/) and [Nocturne Concert](nocturne-concert/) contain plugin prototypes built with VOLUND. The repository provides source code.
- [Measurements across 88 keys](live-wasm/study/scale1500/keys.csv) and [experiment history](live-wasm/study/) document earlier versions and their limitations.
