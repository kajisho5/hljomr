# Taiko · Shell breathing between two tacked heads

**TAI · I-074 · Research proposal** · [Original plan](DESIGN.md) · [Source](voice.rs) · [I-067 software DOI](https://doi.org/10.5281/zenodo.25824859) · [All designs](../../docs/disclosure/I-074/)

## Implemented baseline

[Current solver](../../shared/voices/src/struck.rs) · The membrane model uses 1.17 ms contact and a decay parameter of 1.1 s. The second oscillator exchanges velocity with the first. It is a reduced representation of a coupled structure.

At MIDI 38, 48 kHz and touch 0.72, the [archived probe](../../docs/disclosure/I-059/results.csv) measured peak 0.347435, first-second RMS -22.703477 dBFS and spectral centroid 155.710825 Hz. These describe a synthesized note.

The closest [equal-input comparison](../../docs/disclosure/I-074/identity.csv) across three test notes was Timpani (TMP) at MIDI 72 with absolute cosine 0.74946295. This is a digital stress input, possibly outside the acoustic range. Use it to check for copied output, not to rank realism.

## Proposed mechanism

Connect head edges to the shell at discrete tack locations. Use one radial shell coordinate and a distinct enclosed-air state. Return forces at each head independently.

Use the [impact equations and initialization](../../docs/disclosure/I-074/protocol.md#impact) and record both internal and radiated signals. These parameter values are experimental settings. The following trial has not been run.

## Controlled trial

Strike at 0, 0.5 and 0.8 radius. Compare free and fixed shell motion with enclosed air connected, then suppress the air path alone.

## What would disprove the explanation?

Measure rear-head velocity and shell radiation share. Reject attribution to shell motion if the transfer survives removal of both coupling paths.

## Regression checks

Replay the dry reference from the repository root with `cargo run --release --offline --locked --manifest-path shared/voices/Cargo.toml -- TAI 38 0.72` (raw mono f32le, 48 kHz, redirect to an audio pipe). Retain the unmodified probe for comparison. Apply the [single-note gates](../../docs/disclosure/I-074/protocol.md#single-note-gates) and test the control below before adopting a change. Check modal frequencies directly. A MIDI label alone does not establish a perceived pitch.

## Prior work to compare

- [US 5777255, claims 1–2](../../docs/disclosure/I-074/prior-art.md#us5777255) — A resonator-dependent excitation pulse passes through a trigger-dependent filter into a filtered delay-line model. A dependent claim uses collision velocity. Resolve force during contact and log mechanical work. Compare against a fixed impulse at equal energy.
- [US 12793682, claim 10](../../docs/disclosure/I-074/prior-art.md#us12793682) — A percussion kit mounts an actuator externally across a gap from the vibrating surface and drives it with an electrical signal representing percussion performance sound. A numerical contact patch does not describe this hardware. Recheck when integrating actuators.
- [US 5317104, claim 1](../../docs/disclosure/I-074/prior-art.md#us5317104) — Noise is split into bands, tapered with decaying and constant portions, recombined and spatially convolved with a dry signal. Check the decay before adding a room response. Do not credit the hall with energy transfer inside the instrument.

[Percussion Instruments](https://www.dsprelated.com/freebooks/pasp/Percussion_Instruments.html) · [State Space Modal Synthesis](https://www.dsprelated.com/freebooks/pasp/State_Space_Modal_Synthesis.html) · [Search scope and open questions](../../docs/disclosure/I-074/prior-art.md)
