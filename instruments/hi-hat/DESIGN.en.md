# Hi-hat · Pedal closure with surviving plate motion

**HHT · I-074 · Research proposal** · [Original plan](DESIGN.md) · [Source](voice.rs) · [I-067 software DOI](https://doi.org/10.5281/zenodo.25824490) · [All designs](../../docs/disclosure/I-074/)

## Implemented baseline

[Current solver](../../shared/voices/src/struck.rs) · The plate model uses 0.057 ms contact and a decay parameter of 0.225 s. The second oscillator exchanges velocity with the first. It is a reduced representation of a coupled structure.

At MIDI 76, 48 kHz and touch 0.72, the [archived probe](../../docs/disclosure/I-059/results.csv) measured peak 0.295446, first-second RMS -29.601775 dBFS and spectral centroid 5777.901243 Hz. These describe a synthesized note.

The closest [equal-input comparison](../../docs/disclosure/I-074/identity.csv) across three test notes was Xylophone (XYL) at MIDI 72 with absolute cosine 0.24960340. This is a digital stress input, possibly outside the acoustic range. Use it to check for copied output, not to rank realism.

## Proposed mechanism

Model upper and lower cymbal edges at eight azimuths. Add tilt and pedal displacement to each gap. Store both plates’ flexural states through the first closure.

Use the [impact equations and initialization](../../docs/disclosure/I-074/protocol.md#impact) and record both internal and radiated signals. These parameter values are experimental settings. The following trial has not been run.

## Controlled trial

Start at 0, 2 or 8 mm, close at 150 ms and reopen after 70 ms. Repeat at 16 azimuths and with a gain-only choke.

### Keep pedal work visible

For a 0.17 m radius and 0.25° tilt, set the initial gap to the minimum edge separation plus R sin(tilt)(1−cos θ) at azimuth θ. Close over 20 ms. At closure use a finite 2 N pedal preload for 70 ms, then release. Sum all station reactions into the pedal force and divide the distributed contact stiffness between stations. In the silent control disable impact, preload and motion before testing a stationary gap.

## What would disprove the explanation?

Count distinct contact clusters and measure the reopened tail. Reject any reopen burst from motionless plates with no actuator work.

## Regression checks

Replay the dry reference from the repository root with `cargo run --release --offline --locked --manifest-path shared/voices/Cargo.toml -- HHT 76 0.72` (raw mono f32le, 48 kHz, redirect to an audio pipe). Retain the unmodified probe for comparison. Apply the [single-note gates](../../docs/disclosure/I-074/protocol.md#single-note-gates) and test the control below before adopting a change. Check modal frequencies directly. A MIDI label alone does not establish a perceived pitch.

## Prior work to compare

- [US 5777255, claims 1–2](../../docs/disclosure/I-074/prior-art.md#us5777255) — A resonator-dependent excitation pulse passes through a trigger-dependent filter into a filtered delay-line model. A dependent claim uses collision velocity. Resolve force during contact and log mechanical work. Compare against a fixed impulse at equal energy.
- [US 5317104, claim 1](../../docs/disclosure/I-074/prior-art.md#us5317104) — Noise is split into bands, tapered with decaying and constant portions, recombined and spatially convolved with a dry signal. Check the decay before adding a room response. Do not credit the hall with energy transfer inside the instrument.
- [US 12793682, claim 10](../../docs/disclosure/I-074/prior-art.md#us12793682) — A percussion kit mounts an actuator externally across a gap from the vibrating surface and drives it with an electrical signal representing percussion performance sound. A numerical contact patch does not describe this hardware. Recheck when integrating actuators.

[Percussion Instruments](https://www.dsprelated.com/freebooks/pasp/Percussion_Instruments.html) · [State Space Modal Synthesis](https://www.dsprelated.com/freebooks/pasp/State_Space_Modal_Synthesis.html) · [Search scope and open questions](../../docs/disclosure/I-074/prior-art.md)
