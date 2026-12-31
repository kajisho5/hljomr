# Viola da gamba · A tied fret and a lossy finger

**VDG · I-074 · Research proposal** · [Original plan](DESIGN.md) · [Source](voice.rs) · [I-067 software DOI](https://doi.org/10.5281/zenodo.25824949) · [All designs](../../docs/disclosure/I-074/)

## Implemented baseline

[Current solver](../../shared/voices/src/bow.rs) · Bow contact fraction 0.138, friction control 2.265, body and air resonances 257.0 and 155.0 Hz. The active string sees passive open-string modes through the bridge.

At MIDI 50, 48 kHz and touch 0.72, the [archived probe](../../docs/disclosure/I-059/results.csv) measured peak 0.316731, first-second RMS -19.453250 dBFS and spectral centroid 475.412262 Hz. These describe a synthesized note.

The closest [equal-input comparison](../../docs/disclosure/I-074/identity.csv) across three test notes was Marimba (MRB) at MIDI 60 with absolute cosine 0.67071421. This is a digital stress input, possibly outside the acoustic range. Use it to check for copied output, not to rank realism.

## Proposed mechanism

Represent a fret as a one-sided support and the finger behind it as a separate dashpot. Include the short segment in the boundary work.

Use the [bow equations and initialization](../../docs/disclosure/I-074/protocol.md#bow) and record both internal and radiated signals. These parameter values are experimental settings. The following trial has not been run.

## Controlled trial

Set finger distance behind the fret to 3, 6 and 9 mm. Lift the bow at 600 ms and repeat with a rigid single support.

## What would disprove the explanation?

Measure fret contacts and 300 ms residual sympathetic power. Reject a result unchanged when the short segment is completely blocked but credited to that segment.

## Regression checks

Replay the dry reference from the repository root with `cargo run --release --offline --locked --manifest-path shared/voices/Cargo.toml -- VDG 50 0.72` (raw mono f32le, 48 kHz, redirect to an audio pipe). Retain the unmodified probe for comparison. Apply the [single-note gates](../../docs/disclosure/I-074/protocol.md#single-note-gates) and test the control below before adopting a change. Verify the steady reference pitch separately from any deliberate bend.

## Prior work to compare

- [US 5512705, claim 1](../../docs/disclosure/I-074/prior-art.md#us5512705) — A reciprocating vibration loop uses delay-period memory and delay-ratio memory to partition delay according to pitch and excitation location. Distinguish a moving contact force from reading an already computed vibration at another location.
- [US 5587548, claim 1](../../docs/disclosure/I-074/prior-art.md#us5587548) — A pitch-related filtered delay loop is excited using one part of a resonator response. Another part acts on the output. Compare two-way loading with the same resonator applied only after synthesis.
- [US 5578780, claim 1](../../docs/disclosure/I-074/prior-art.md#us5578780) — Detected and designated pitch drive real-time delay correction from an initial delay. Measure pitch without closing a tuning correction loop around the candidate.

[Digital Waveguide Bowed String](https://www.dsprelated.com/freebooks/pasp/Digital_Waveguide_Bowed_String.html) · [Two Resonance Guitar Bridge](https://www.dsprelated.com/freebooks/pasp/Two_Resonance_Guitar_Bridge.html) · [Search scope and open questions](../../docs/disclosure/I-074/prior-art.md)
