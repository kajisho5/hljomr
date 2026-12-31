# Piano MIDI mixer

[Grand piano](../) · [日本語](README.ja.md)

MIDI describes the notes and timing of a performance. This mixer combines short sounds that the piano model has already calculated. It works in mono at 24 kHz and approximates pedal and chord interactions to keep playback light.

For the piano model that calculates string interactions during playback, see [Nocturne Live](../live-wasm/).

## Build and test

Run these commands in this directory with Rust and Cargo installed.

```sh
rustup target add wasm32-unknown-unknown
cargo test --release --locked --offline
cargo build --release --locked --offline --target wasm32-unknown-unknown
```

[Implementation details in Japanese](README.ja.md)
