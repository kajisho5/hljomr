# Nocturne Live

[Grand piano](../) · [日本語](README.ja.md) · [Piano research in English](../../../README.en.md)

Nocturne Live calculates an 88-key piano while you play. It compiles Rust to WebAssembly so the audio engine can run in a browser. The listening room controls, MIDI player and comparison interface are maintained separately.

## Build the audio engine

From `instruments/piano`, run the following commands with Rust, Cargo and Node.js installed.

```sh
rustup target add wasm32-unknown-unknown
RUSTFLAGS='-Ctarget-feature=+simd128' cargo build --locked --release --target wasm32-unknown-unknown --manifest-path live-wasm/Cargo.toml
node live-wasm/study/paths/verify.cjs live-wasm/target/wasm32-unknown-unknown/release/nocturne_live.wasm
```

This produces and checks the audio engine. It does not start a website.

[Experiment index](study/) · [Measurements across all keys](study/scale1500/keys.csv) · [Detailed build notes in Japanese](README.ja.md)
