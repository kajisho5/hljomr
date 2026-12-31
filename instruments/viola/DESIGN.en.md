# Viola · Air mode versus bow capture

**VLA · I-074 · Research proposal** · [Original plan](DESIGN.md) · [Source](voice.rs) · [I-067 software DOI](https://doi.org/10.5281/zenodo.25824955) · [All designs](../../docs/disclosure/I-074/)

## Implemented baseline

[Current solver](../../shared/voices/src/bow.rs) · Bow contact fraction 0.115, friction control 2.36, body and air resonances 385.0 and 240.0 Hz. The active string sees passive open-string modes through the bridge.

At MIDI 55, 48 kHz and touch 0.72, the [archived probe](../../docs/disclosure/I-059/results.csv) measured peak 0.392993, first-second RMS -17.276257 dBFS and spectral centroid 535.701090 Hz. These describe a synthesized note.

The closest [equal-input comparison](../../docs/disclosure/I-074/identity.csv) across three test notes was Cello (VCL) at MIDI 72 with absolute cosine 0.72188812. This is a digital stress input, possibly outside the acoustic range. Use it to check for copied output, not to rank realism.

## Proposed mechanism

On a 370 mm C string combine bridge mobility with a separate cavity mode. Split outgoing body radiation from the velocity fed to the bow solver.

Use the [bow equations and initialization](../../docs/disclosure/I-074/protocol.md#bow) and record both internal and radiated signals. These parameter values are experimental settings. The following trial has not been run.

## Controlled trial

Use 0.25 m/s at 0.3, 0.6 and 0.9 N. Shift only the cavity frequency ±8% and repeat with its feedback muted but its radiated output retained.

## What would disprove the explanation?

Measure time to five consecutive periods within 2% of their median. Reject a cavity-dependent capture time when only the output mix changed.

## Regression checks

Replay the dry reference from the repository root with `cargo run --release --offline --locked --manifest-path shared/voices/Cargo.toml -- VLA 55 0.72` (raw mono f32le, 48 kHz, redirect to an audio pipe). Retain the unmodified probe for comparison. Apply the [single-note gates](../../docs/disclosure/I-074/protocol.md#single-note-gates) and test the control below before adopting a change. Verify the steady reference pitch separately from any deliberate bend.

## Prior work to compare

- [US 5512705, claim 1](../../docs/disclosure/I-074/prior-art.md#us5512705) — A reciprocating vibration loop uses delay-period memory and delay-ratio memory to partition delay according to pitch and excitation location. Distinguish a moving contact force from reading an already computed vibration at another location.
- [US 5587548, claim 1](../../docs/disclosure/I-074/prior-art.md#us5587548) — A pitch-related filtered delay loop is excited using one part of a resonator response. Another part acts on the output. Compare two-way loading with the same resonator applied only after synthesis.
- [US 5578780, claim 1](../../docs/disclosure/I-074/prior-art.md#us5578780) — Detected and designated pitch drive real-time delay correction from an initial delay. Measure pitch without closing a tuning correction loop around the candidate.

[Digital Waveguide Bowed String](https://www.dsprelated.com/freebooks/pasp/Digital_Waveguide_Bowed_String.html) · [Two Resonance Guitar Bridge](https://www.dsprelated.com/freebooks/pasp/Two_Resonance_Guitar_Bridge.html) · [Search scope and open questions](../../docs/disclosure/I-074/prior-art.md)
