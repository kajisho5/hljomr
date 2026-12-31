# Banjo · Rocking of a two-foot bridge

**BNJ · I-074 · Research proposal** · [Original plan](DESIGN.md) · [Source](voice.rs) · [I-067 software DOI](https://doi.org/10.5281/zenodo.25824169) · [All designs](../../docs/disclosure/I-074/)

## Implemented baseline

[Current solver](../../shared/voices/src/struck.rs) · Release point 0.084 of the length, stiffness control 0.00011, course offset 0.0 cents and buzz control 0.0. The string uses a finite pulse and damped partials.

At MIDI 59, 48 kHz and touch 0.72, the [archived probe](../../docs/disclosure/I-059/results.csv) measured peak 0.328575, first-second RMS -26.554262 dBFS and spectral centroid 706.968023 Hz. These describe a synthesized note.

The closest [equal-input comparison](../../docs/disclosure/I-074/identity.csv) across three test notes was Biwa (BWA) at MIDI 48 with absolute cosine 0.85042396. This is a digital stress input, possibly outside the acoustic range. Use it to check for copied output, not to rank realism.

## Proposed mechanism

Project two foot forces onto a circular head. Split equal translation from opposite rocking motion and return the local velocities to each foot.

Use the [pluck equations and initialization](../../docs/disclosure/I-074/protocol.md#pluck) and record both internal and radiated signals. These parameter values are experimental settings. The following trial has not been run.

## Controlled trial

Use open G3 and head tension factors 0.8, 1 and 1.2. Compare symmetric and antisymmetric loads at the same total input work.

## What would disprove the explanation?

Measure head resonance and decay of G3. Reject a net translation of a perfectly symmetric head driven only by an antisymmetric pair.

## Regression checks

Replay the dry reference from the repository root with `cargo run --release --offline --locked --manifest-path shared/voices/Cargo.toml -- BNJ 59 0.72` (raw mono f32le, 48 kHz, redirect to an audio pipe). Retain the unmodified probe for comparison. Apply the [single-note gates](../../docs/disclosure/I-074/protocol.md#single-note-gates) and test the control below before adopting a change. Verify the steady reference pitch separately from any deliberate bend.

## Prior work to compare

- [US 4649783, claim 1](../../docs/disclosure/I-074/prior-art.md#us4649783) — Cyclic storage initialized at least partly randomly, combination of delayed values and selected write-back at a pitch-independent readout rate. Compare deterministic initial displacement with subsequent energy transfer. Do not count a different noise seed as a change in mechanism.
- [US 5587548, claim 1](../../docs/disclosure/I-074/prior-art.md#us5587548) — A pitch-related filtered delay loop is excited using one part of a resonator response. Another part acts on the output. Compare two-way loading with the same resonator applied only after synthesis.
- [US 5777255, claims 1–2](../../docs/disclosure/I-074/prior-art.md#us5777255) — A resonator-dependent excitation pulse passes through a trigger-dependent filter into a filtered delay-line model. A dependent claim uses collision velocity. Resolve force during contact and log mechanical work. Compare against a fixed impulse at equal energy.

[Ideal Plucked String](https://www.dsprelated.com/freebooks/pasp/Ideal_Plucked_String.html) · [Two Resonance Guitar Bridge](https://www.dsprelated.com/freebooks/pasp/Two_Resonance_Guitar_Bridge.html) · [Search scope and open questions](../../docs/disclosure/I-074/prior-art.md)
