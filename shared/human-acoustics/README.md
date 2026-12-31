# People in the sound path

[HLJOMR](../../README.md) · [日本語](README.ja.md) · [Stage example](examples/stage.rs)

A seated player can block some of the sound traveling from an instrument to a microphone. A person in the audience can also reflect sound toward a listener.

This Rust library estimates those effects from the positions of the source, the person and the receiver. It models a stationary person and one scattering event. The coefficients are preliminary assumptions.

## Try the stage example

From this directory, run the following with Cargo.

```sh
cargo run --offline --locked --example stage
```

The example uses a violin, cello and piano as sound sources and compares two listening positions. It calculates acoustic paths. It does not render a concert.

[Integration details in Japanese](README.ja.md) · [Browser checks](web.test.js)
