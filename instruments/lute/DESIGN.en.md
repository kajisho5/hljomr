# Lute · Staggered release of a gut course

**LUT · I-074 · Research proposal** · [Original plan](DESIGN.md) · [Source](voice.rs) · [I-067 software DOI](https://doi.org/10.5281/zenodo.25824527) · [All designs](../../docs/disclosure/I-074/)

## Implemented baseline

[Current solver](../../shared/voices/src/struck.rs) · Release point 0.24 of the length, stiffness control 6e-05, course offset 5.2 cents and buzz control 0.0. The string uses a finite pulse and damped partials.

At MIDI 57, 48 kHz and touch 0.72, the [archived probe](../../docs/disclosure/I-059/results.csv) measured peak 0.246967, first-second RMS -21.629855 dBFS and spectral centroid 352.074811 Hz. These describe a synthesized note.

The closest [equal-input comparison](../../docs/disclosure/I-074/identity.csv) across three test notes was Concert harp (HRP) at MIDI 48 with absolute cosine 0.81832673. This is a digital stress input, possibly outside the acoustic range. Use it to check for copied output, not to rank realism.

## Proposed mechanism

Give each course member independent line density and loss. Store the two finger contact histories and exchange energy only through bridge motion.

Use the [pluck equations and initialization](../../docs/disclosure/I-074/protocol.md#pluck) and record both internal and radiated signals. These parameter values are experimental settings. The following trial has not been run.

## Controlled trial

Cross 0, 0.5 and 1% tension offset with 0 and 4 ms release lag. Exchange the identities of the earlier and later strings.

## What would disprove the explanation?

Measure first 100 ms peak and later beat period. Reject a beat-rate change due to lag alone in the uncoupled linear control.

## Regression checks

Replay the dry reference from the repository root with `cargo run --release --offline --locked --manifest-path shared/voices/Cargo.toml -- LUT 57 0.72` (raw mono f32le, 48 kHz, redirect to an audio pipe). Retain the unmodified probe for comparison. Apply the [single-note gates](../../docs/disclosure/I-074/protocol.md#single-note-gates) and test the control below before adopting a change. Verify the steady reference pitch separately from any deliberate bend.

## Prior work to compare

- [US 5290969, claim 1](../../docs/disclosure/I-074/prior-art.md#us5290969) — Simultaneous excitation of multiple loops with potentially unequal delays, using operating data and feedback from at least one loop. Several pitched elements can exchange energy. Trace the work received by each passive element before attributing any change to coupling.
- [US 5587548, claim 1](../../docs/disclosure/I-074/prior-art.md#us5587548) — A pitch-related filtered delay loop is excited using one part of a resonator response. Another part acts on the output. Compare two-way loading with the same resonator applied only after synthesis.

[Ideal Plucked String](https://www.dsprelated.com/freebooks/pasp/Ideal_Plucked_String.html) · [Two Resonance Guitar Bridge](https://www.dsprelated.com/freebooks/pasp/Two_Resonance_Guitar_Bridge.html) · [Search scope and open questions](../../docs/disclosure/I-074/prior-art.md)
