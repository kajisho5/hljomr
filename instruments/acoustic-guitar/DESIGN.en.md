# Steel-string acoustic guitar · Pick width versus the air resonance

**AGT · I-074 · Research proposal** · [Original plan](DESIGN.md) · [Source](voice.rs) · [I-067 software DOI](https://doi.org/10.5281/zenodo.25823892) · [All designs](../../docs/disclosure/I-074/)

## Implemented baseline

[Current solver](../../shared/voices/src/struck.rs) · Release point 0.145 of the length, stiffness control 0.00014, course offset 0.0 cents and buzz control 0.0. The string uses a finite pulse and damped partials.

At MIDI 52, 48 kHz and touch 0.72, the [archived probe](../../docs/disclosure/I-059/results.csv) measured peak 0.238821, first-second RMS -21.554747 dBFS and spectral centroid 265.412191 Hz. These describe a synthesized note.

The closest [equal-input comparison](../../docs/disclosure/I-074/identity.csv) across three test notes was Electric guitar (EGT) at MIDI 48 with absolute cosine 0.93457022. This is a digital stress input, possibly outside the acoustic range. Use it to check for copied output, not to rank realism.

## Proposed mechanism

Average the transverse mode over a finite pick width. Send the resulting bridge force to separate top and air modes linked by displaced volume.

Use the [pluck equations and initialization](../../docs/disclosure/I-074/protocol.md#pluck) and record both internal and radiated signals. These parameter values are experimental settings. The following trial has not been run.

## Controlled trial

Pluck open E2 at L/5, L/7 and L/9 with widths 1 and 5 mm. Shift the air resonance by 10% without moving the pick.

## What would disprove the explanation?

Track the fifth, seventh and ninth partial notches at the string and microphone. Reject an air-induced notch reported as a string node.

## Regression checks

Replay the dry reference from the repository root with `cargo run --release --offline --locked --manifest-path shared/voices/Cargo.toml -- AGT 52 0.72` (raw mono f32le, 48 kHz, redirect to an audio pipe). Retain the unmodified probe for comparison. Apply the [single-note gates](../../docs/disclosure/I-074/protocol.md#single-note-gates) and test the control below before adopting a change. Verify the steady reference pitch separately from any deliberate bend.

## Prior work to compare

- [US 4649783, claim 1](../../docs/disclosure/I-074/prior-art.md#us4649783) — Cyclic storage initialized at least partly randomly, combination of delayed values and selected write-back at a pitch-independent readout rate. Compare deterministic initial displacement with subsequent energy transfer. Do not count a different noise seed as a change in mechanism.
- [US 5587548, claim 1](../../docs/disclosure/I-074/prior-art.md#us5587548) — A pitch-related filtered delay loop is excited using one part of a resonator response. Another part acts on the output. Compare two-way loading with the same resonator applied only after synthesis.
- [US 5777255, claims 1–2](../../docs/disclosure/I-074/prior-art.md#us5777255) — A resonator-dependent excitation pulse passes through a trigger-dependent filter into a filtered delay-line model. A dependent claim uses collision velocity. Resolve force during contact and log mechanical work. Compare against a fixed impulse at equal energy.

[Ideal Plucked String](https://www.dsprelated.com/freebooks/pasp/Ideal_Plucked_String.html) · [Two Resonance Guitar Bridge](https://www.dsprelated.com/freebooks/pasp/Two_Resonance_Guitar_Bridge.html) · [Search scope and open questions](../../docs/disclosure/I-074/prior-art.md)
