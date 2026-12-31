# Vibraphone · Rotor loading versus amplitude modulation

**VIB · I-074 · Research proposal** · [Original plan](DESIGN.md) · [Source](voice.rs) · [I-067 software DOI](https://doi.org/10.5281/zenodo.25824953) · [All designs](../../docs/disclosure/I-074/)

## Implemented baseline

[Current solver](../../shared/voices/src/struck.rs) · The rotor model uses 0.54 ms contact and a decay parameter of 2.24 s. The second oscillator exchanges velocity with the first. It is a reduced representation of a coupled structure.

At MIDI 65, 48 kHz and touch 0.72, the [archived probe](../../docs/disclosure/I-059/results.csv) measured peak 0.221929, first-second RMS -22.114203 dBFS and spectral centroid 475.179425 Hz. These describe a synthesized note.

The closest [equal-input comparison](../../docs/disclosure/I-074/identity.csv) across three test notes was Concert harp (HRP) at MIDI 72 with absolute cosine 0.80109526. This is a digital stress input, possibly outside the acoustic range. Use it to check for copied output, not to rank realism.

## Proposed mechanism

Use projected vane area proportional to the absolute cosine of shaft angle. Vary bar-to-tube coupling reciprocally while retaining both oscillator states.

Use the [impact equations and initialization](../../docs/disclosure/I-074/protocol.md#impact) and record both internal and radiated signals. These parameter values are experimental settings. The following trial has not been run.

## Controlled trial

Run at 0, 2 and 4 revolutions/s and stop at open and closed angles. Compare an amplitude multiplier fitted to the observed envelope.

## What would disprove the explanation?

Measure phase modulation and sidebands at twice shaft speed for the symmetric vane. Reject sidebands at rest or a claimed mechanical change with invariant bar motion.

## Regression checks

Replay the dry reference from the repository root with `cargo run --release --offline --locked --manifest-path shared/voices/Cargo.toml -- VIB 65 0.72` (raw mono f32le, 48 kHz, redirect to an audio pipe). Retain the unmodified probe for comparison. Apply the [single-note gates](../../docs/disclosure/I-074/protocol.md#single-note-gates) and test the control below before adopting a change. Check modal frequencies directly. A MIDI label alone does not establish a perceived pitch.

## Prior work to compare

- [US 5777255, claims 1–2](../../docs/disclosure/I-074/prior-art.md#us5777255) — A resonator-dependent excitation pulse passes through a trigger-dependent filter into a filtered delay-line model. A dependent claim uses collision velocity. Resolve force during contact and log mechanical work. Compare against a fixed impulse at equal energy.
- [US 5587548, claim 1](../../docs/disclosure/I-074/prior-art.md#us5587548) — A pitch-related filtered delay loop is excited using one part of a resonator response. Another part acts on the output. Compare two-way loading with the same resonator applied only after synthesis.
- [US 5317104, claim 1](../../docs/disclosure/I-074/prior-art.md#us5317104) — Noise is split into bands, tapered with decaying and constant portions, recombined and spatially convolved with a dry signal. Check the decay before adding a room response. Do not credit the hall with energy transfer inside the instrument.

[Percussion Instruments](https://www.dsprelated.com/freebooks/pasp/Percussion_Instruments.html) · [State Space Modal Synthesis](https://www.dsprelated.com/freebooks/pasp/State_Space_Modal_Synthesis.html) · [Search scope and open questions](../../docs/disclosure/I-074/prior-art.md)
