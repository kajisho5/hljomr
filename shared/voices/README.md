# Play a single note

[HLJOMR](../../README.md) · [日本語](README.ja.md) · [Instrument catalog](../../instruments/) · [Measurements](../../docs/disclosure/I-059/)

This Rust library contains 98 early instrument models. Each can play an isolated note. The [piano](../../instruments/piano/) and [violin](../../instruments/violin/) have separate engines.

## Listen

Install [Rust 1.85 or newer](https://rustup.rs/) and [FFmpeg with ffplay](https://ffmpeg.org/download.html). Run these commands in `shared/voices`. Start at low volume.

```sh
cargo run --release --offline --locked -- list
cargo run --release --offline --locked -- cello | ffplay -nodisp -autoexit -f f32le -ar 48000 -i -
cargo run --release --offline --locked -- shakuhachi 62 0.72 | ffplay -nodisp -autoexit -f f32le -ar 48000 -i -
```

The list shows the name, short ID, sound source and suggested note for each instrument. Use either the name or the ID. The last two numbers are optional.

- **Note** uses MIDI numbering. 60 is middle C and 69 is A at 440 Hz. For drums, changing the number shifts the resonances. The accepted range of 24 to 96 extends beyond what some real instruments can play.
- **Touch** ranges from 0 for silence to 1 for the strongest input. The default is 0.72. It affects how the instrument vibrates.

You hear one second of playing and one second after release. Drums decay from the first strike. The player fades the final 150 milliseconds so a long tail ends smoothly.

If you see `ffplay: command not found`, check that your FFmpeg installation includes ffplay and that it is on your PATH. If you hear noise, check the playback format. The command sends raw mono 48 kHz floating-point audio through the pipe. Use a shell that passes binary data unchanged, such as Bash or PowerShell 7.4 and later.

## How the models work

Each instrument has a small `voice.rs` file in its own folder. The [build script](build.rs) collects those settings into a single library. The numbers are research assumptions. They do not represent measurements of a particular instrument.

### Bow

[Five bowed strings](src/bow.rs) track waves on both sides of the bow. The string grips the bow until it slips, and the returning waves affect the next slip. A [passive bridge](../bridge/src/lib.rs) returns energy from three modes on each unplayed string. Body resonances shape the sound.

### Pluck

[19 plucked and keyboard models](src/struck.rs) use the position of the pluck to determine which overtones ring out. The release takes a finite time and each partial has its own damping. Some add a second string, a magnetic pickup or a brief buzz. The keyboard models in this group simplify the motion of the key and string.

### Pipe

[41 wind and reed models](src/pipe.rs) use different airflow curves for air jets, single and double reeds, cylindrical reed instruments, lips and free reeds. Pressure returns from the resonances to the airflow calculation. Brass radiation depends on an assumed bell diameter. The horn also models partial shading by the hand. Pitch is an input. The models do not yet predict pitch from tube geometry and fingering.

### Strike

[33 struck instruments](src/struck.rs) use the duration of contact and a set of vibrating modes to represent bars, plates and membranes. The first mode exchanges energy with a second resonator. Some include a pitch sweep, a rattle or a changing resonator opening.

## For developers

Select an entry from [BANK](src/lib.rs), call `start(rate, midi, touch)` outside the audio callback, fill a buffer with `render(&mut block)`, then call `release()` and keep rendering the tail. Each voice owns its state. Output is mono at 44,100 to 96,000 Hz. Allow headroom when mixing voices.

The [gesture example](examples/gesture.rs) demonstrates continuous bow and breath effort and manual damping. Call `effort(0.6)` on a held wind or bowed voice. Both effort and damping accept values from 0 to 1. Call `damp(0.5)` to add loss to a struck or plucked voice. Before the first sample, `variation(1)` changes the deterministic noise seed. Only models using noise respond. The ordinary output has a soft knee above 0.90. For diagnostics, `raw_sample()` advances the same voice without that guard.

Run the checks from this directory. The measurement scripts require Python 3 and NumPy. The probe stream includes text headers and raw samples. Send it only to the measurement script.

```sh
cargo test --locked --offline
cargo run --release --locked --offline -- probe | python3 measure.py > /tmp/hljomr-reference.csv
python3 compare.py target/release/hljomr-voices > /tmp/hljomr-extra.csv
```

[Initial measurements](../../docs/disclosure/I-055/) · [Follow-up tests](../../docs/disclosure/I-056/) · [Technical details in Japanese](README.ja.md)
