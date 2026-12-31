# Trumpet · Steepening in the bore versus bell brightness

**TPT · I-074 · Research proposal** · [Original plan](DESIGN.md) · [Source](voice.rs) · [I-067 software DOI](https://doi.org/10.5281/zenodo.25824904) · [All designs](../../docs/disclosure/I-074/)

## Implemented baseline

[Current solver](../../shared/voices/src/pipe.rs) · The lip driver uses a 1580.0 Hz formant and 0.009 s smoothing time. Bore pressure feeds back into flow. The oscillator sets pitch in this version, so onset and fingering predictions need an independent solver.

At MIDI 67, 48 kHz and touch 0.72, the [archived probe](../../docs/disclosure/I-059/results.csv) measured peak 0.094253, first-second RMS -26.796915 dBFS and spectral centroid 623.642885 Hz. These describe a synthesized note.

The closest [equal-input comparison](../../docs/disclosure/I-074/identity.csv) across three test notes was Alto trombone (ATB) at MIDI 48 with absolute cosine 0.99408746. This is a digital stress input, possibly outside the acoustic range. Use it to check for copied output, not to rank realism.

## Proposed mechanism

Drive a cup and cylindrical section with a pressure-driven lip. Test bounded pressure-dependent propagation speed in the straight section before the flare. Log the wave on both sides.

Use the [flow equations and initialization](../../docs/disclosure/I-074/protocol.md#flow) and record both internal and radiated signals. These parameter values are experimental settings. The following trial has not been run.

## Controlled trial

Hold lip tension and use 1, 2 and 4 kPa. Compare linear propagation with the same bell filter and an oversampled nonlinear path.

## What would disprove the explanation?

Measure energy above 2 kHz before and after the flare. Reject brightening caused by folded frequencies or a change present only at the output.

## Regression checks

Replay the dry reference from the repository root with `cargo run --release --offline --locked --manifest-path shared/voices/Cargo.toml -- TPT 67 0.72` (raw mono f32le, 48 kHz, redirect to an audio pipe). Retain the unmodified probe for comparison. Apply the [single-note gates](../../docs/disclosure/I-074/protocol.md#single-note-gates) and test the control below before adopting a change. Verify the steady reference pitch separately from any deliberate bend.

## Prior work to compare

- [US 6284965, claim 1](../../docs/disclosure/I-074/prior-art.md#us6284965) — An acoustic tube uses a pitch-related filtered delay loop and an IIR response truncated after a predetermined sample count. Measure inlet pressure and outgoing power separately. For the proposed modal loads use stable poles and retain the tail.
- [US 5286913, claims 1–2](../../docs/disclosure/I-074/prior-art.md#us5286913) — Player variation controls a time-varying loop filter. Excitation also responds to delayed output. Claim 2 includes lip or mouth sensing. Distinguish a prescribed filter sweep from a pressure or impedance change at the source.
- [US 5578780, claim 1](../../docs/disclosure/I-074/prior-art.md#us5578780) — Detected and designated pitch drive real-time delay correction from an initial delay. Measure pitch without closing a tuning correction loop around the candidate.

[Brasses](https://www.dsprelated.com/freebooks/pasp/Brasses.html) · [State Space Modal Synthesis](https://www.dsprelated.com/freebooks/pasp/State_Space_Modal_Synthesis.html) · [Search scope and open questions](../../docs/disclosure/I-074/prior-art.md)
