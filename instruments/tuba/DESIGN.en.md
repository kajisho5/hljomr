# Tuba · Pedal-note capture versus an imposed subharmonic

**TUB · I-074 · Research proposal** · [Original plan](DESIGN.md) · [Source](voice.rs) · [I-067 software DOI](https://doi.org/10.5281/zenodo.25824927) · [All designs](../../docs/disclosure/I-074/)

## Implemented baseline

[Current solver](../../shared/voices/src/pipe.rs) · The lip driver uses a 324.0 Hz formant and 0.028 s smoothing time. Bore pressure feeds back into flow. The oscillator sets pitch in this version, so onset and fingering predictions need an independent solver.

At MIDI 36, 48 kHz and touch 0.72, the [archived probe](../../docs/disclosure/I-059/results.csv) measured peak 0.052148, first-second RMS -31.301190 dBFS and spectral centroid 84.547584 Hz. These describe a synthesized note.

The closest [equal-input comparison](../../docs/disclosure/I-074/identity.csv) across three test notes was Sousaphone (SUS) at MIDI 72 with absolute cosine 0.99732444. This is a digital stress input, possibly outside the acoustic range. Use it to check for copied output, not to rank realism.

## Proposed mechanism

Allow a compliant lip to couple to the whole bore. Reduce lip tension without injecting an oscillator at half the second resonance.

Use the [flow equations and initialization](../../docs/disclosure/I-074/protocol.md#flow) and record both internal and radiated signals. These parameter values are experimental settings. The following trial has not been run.

## Controlled trial

Use cup volumes 0.8, 1 and 1.2 times nominal. Sweep pressure twice in each direction and restart with a different initial lip perturbation.

## What would disprove the explanation?

Measure the pressure interval with ten stable periods near half the second resonance. Reject a pitch that remains locked after the bore return is disconnected.

## Regression checks

Replay the dry reference from the repository root with `cargo run --release --offline --locked --manifest-path shared/voices/Cargo.toml -- TUB 36 0.72` (raw mono f32le, 48 kHz, redirect to an audio pipe). Retain the unmodified probe for comparison. Apply the [single-note gates](../../docs/disclosure/I-074/protocol.md#single-note-gates) and test the control below before adopting a change. Verify the steady reference pitch separately from any deliberate bend.

## Prior work to compare

- [US 6284965, claim 1](../../docs/disclosure/I-074/prior-art.md#us6284965) — An acoustic tube uses a pitch-related filtered delay loop and an IIR response truncated after a predetermined sample count. Measure inlet pressure and outgoing power separately. For the proposed modal loads use stable poles and retain the tail.
- [US 5286913, claims 1–2](../../docs/disclosure/I-074/prior-art.md#us5286913) — Player variation controls a time-varying loop filter. Excitation also responds to delayed output. Claim 2 includes lip or mouth sensing. Distinguish a prescribed filter sweep from a pressure or impedance change at the source.
- [US 5578780, claim 1](../../docs/disclosure/I-074/prior-art.md#us5578780) — Detected and designated pitch drive real-time delay correction from an initial delay. Measure pitch without closing a tuning correction loop around the candidate.

[Brasses](https://www.dsprelated.com/freebooks/pasp/Brasses.html) · [State Space Modal Synthesis](https://www.dsprelated.com/freebooks/pasp/State_Space_Modal_Synthesis.html) · [Search scope and open questions](../../docs/disclosure/I-074/prior-art.md)
