# Classical guitar · Flesh release followed by nail release

**CGT · I-074 · Research proposal** · [Original plan](DESIGN.md) · [Source](voice.rs) · [I-067 software DOI](https://doi.org/10.5281/zenodo.25824264) · [All designs](../../docs/disclosure/I-074/)

## Implemented baseline

[Current solver](../../shared/voices/src/struck.rs) · Release point 0.208 of the length, stiffness control 8.2e-05, course offset 0.0 cents and buzz control 0.0. The string uses a finite pulse and damped partials.

At MIDI 57, 48 kHz and touch 0.72, the [archived probe](../../docs/disclosure/I-059/results.csv) measured peak 0.267012, first-second RMS -21.947135 dBFS and spectral centroid 342.697182 Hz. These describe a synthesized note.

The closest [equal-input comparison](../../docs/disclosure/I-074/identity.csv) across three test notes was Ukulele (UKE) at MIDI 72 with absolute cosine 0.94792031. This is a digital stress input, possibly outside the acoustic range. Use it to check for copied output, not to rank realism.

## Proposed mechanism

Give the pad and nail different stiffnesses and track their release positions along the first string. Use the residual pad deflection to set the nail’s initial load.

Use the [pluck equations and initialization](../../docs/disclosure/I-074/protocol.md#pluck) and record both internal and radiated signals. These parameter values are experimental settings. The following trial has not been run.

## Controlled trial

Hold the total finger work constant. Leave the nail alone for 0, 1 and 3 ms, then reverse the order as a control.

## What would disprove the explanation?

Measure the first 50 ms fraction in 2–8 kHz and the direction of the initial bridge impulse. Reject a second pulse without corresponding stored or finger energy.

## Regression checks

Replay the dry reference from the repository root with `cargo run --release --offline --locked --manifest-path shared/voices/Cargo.toml -- CGT 57 0.72` (raw mono f32le, 48 kHz, redirect to an audio pipe). Retain the unmodified probe for comparison. Apply the [single-note gates](../../docs/disclosure/I-074/protocol.md#single-note-gates) and test the control below before adopting a change. Verify the steady reference pitch separately from any deliberate bend.

## Prior work to compare

- [US 4649783, claim 1](../../docs/disclosure/I-074/prior-art.md#us4649783) — Cyclic storage initialized at least partly randomly, combination of delayed values and selected write-back at a pitch-independent readout rate. Compare deterministic initial displacement with subsequent energy transfer. Do not count a different noise seed as a change in mechanism.
- [US 5587548, claim 1](../../docs/disclosure/I-074/prior-art.md#us5587548) — A pitch-related filtered delay loop is excited using one part of a resonator response. Another part acts on the output. Compare two-way loading with the same resonator applied only after synthesis.
- [US 5777255, claims 1–2](../../docs/disclosure/I-074/prior-art.md#us5777255) — A resonator-dependent excitation pulse passes through a trigger-dependent filter into a filtered delay-line model. A dependent claim uses collision velocity. Resolve force during contact and log mechanical work. Compare against a fixed impulse at equal energy.

[Ideal Plucked String](https://www.dsprelated.com/freebooks/pasp/Ideal_Plucked_String.html) · [Two Resonance Guitar Bridge](https://www.dsprelated.com/freebooks/pasp/Two_Resonance_Guitar_Bridge.html) · [Search scope and open questions](../../docs/disclosure/I-074/prior-art.md)
