# Concert zither · Separating melody and accompaniment paths

**ZTH · I-074 · Research proposal** · [Original plan](DESIGN.md) · [Source](voice.rs) · [I-067 software DOI](https://doi.org/10.5281/zenodo.25824986) · [All designs](../../docs/disclosure/I-074/)

## Implemented baseline

[Current solver](../../shared/voices/src/struck.rs) · Release point 0.093 of the length, stiffness control 0.00022, course offset 0.0 cents and buzz control 0.0. The string uses a finite pulse and damped partials.

At MIDI 64, 48 kHz and touch 0.72, the [archived probe](../../docs/disclosure/I-059/results.csv) measured peak 0.296673, first-second RMS -22.077594 dBFS and spectral centroid 878.941504 Hz. These describe a synthesized note.

The closest [equal-input comparison](../../docs/disclosure/I-074/identity.csv) across three test notes was Electric bass (EBS) at MIDI 72 with absolute cosine 0.89963580. This is a digital stress input, possibly outside the acoustic range. Use it to check for copied output, not to rank realism.

## Proposed mechanism

Attach a stopped melody string and open accompaniment strings to distinct points on one board. Use the same mode shapes for force injection and velocity return.

Use the [pluck equations and initialization](../../docs/disclosure/I-074/protocol.md#pluck) and record both internal and radiated signals. These parameter values are experimental settings. The following trial has not been run.

## Controlled trial

Pluck one melody note with all accompaniment muted, only its unison open or all open. Swap two bridge locations without changing tuning.

## What would disprove the explanation?

Measure energy received by individual strings and melody decay. Reject a silent-bank response that survives disconnection of every bridge port.

## Regression checks

Replay the dry reference from the repository root with `cargo run --release --offline --locked --manifest-path shared/voices/Cargo.toml -- ZTH 64 0.72` (raw mono f32le, 48 kHz, redirect to an audio pipe). Retain the unmodified probe for comparison. Apply the [single-note gates](../../docs/disclosure/I-074/protocol.md#single-note-gates) and test the control below before adopting a change. Verify the steady reference pitch separately from any deliberate bend.

## Prior work to compare

- [US 5290969, claim 1](../../docs/disclosure/I-074/prior-art.md#us5290969) — Simultaneous excitation of multiple loops with potentially unequal delays, using operating data and feedback from at least one loop. Several pitched elements can exchange energy. Trace the work received by each passive element before attributing any change to coupling.
- [US 5587548, claim 1](../../docs/disclosure/I-074/prior-art.md#us5587548) — A pitch-related filtered delay loop is excited using one part of a resonator response. Another part acts on the output. Compare two-way loading with the same resonator applied only after synthesis.

[Ideal Plucked String](https://www.dsprelated.com/freebooks/pasp/Ideal_Plucked_String.html) · [Two Resonance Guitar Bridge](https://www.dsprelated.com/freebooks/pasp/Two_Resonance_Guitar_Bridge.html) · [Search scope and open questions](../../docs/disclosure/I-074/prior-art.md)
