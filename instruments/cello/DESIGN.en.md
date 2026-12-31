# Cello · Wolf beating under a continuous stop

**VCL · I-074 · Research proposal** · [Original plan](DESIGN.md) · [Source](voice.rs) · [I-067 software DOI](https://doi.org/10.5281/zenodo.25823573) · [All designs](../../docs/disclosure/I-074/)

## Implemented baseline

[Current solver](../../shared/voices/src/bow.rs) · Bow contact fraction 0.091, friction control 2.36, body and air resonances 175.0 and 102.0 Hz. The active string sees passive open-string modes through the bridge.

At MIDI 43, 48 kHz and touch 0.72, the [archived probe](../../docs/disclosure/I-059/results.csv) measured peak 0.338895, first-second RMS -20.346658 dBFS and spectral centroid 425.076899 Hz. These describe a synthesized note.

The closest [equal-input comparison](../../docs/disclosure/I-074/identity.csv) across three test notes was Viola (VLA) at MIDI 72 with absolute cosine 0.72188812. This is a digital stress input, possibly outside the acoustic range. Use it to check for copied output, not to rank realism.

## Proposed mechanism

Keep one G-string state and a 175 Hz bridge-body mode. Feed the mode velocity back at the bridge. Pair the forward sweep with a reversed sweep from its terminal state.

Use the [bow equations and initialization](../../docs/disclosure/I-074/protocol.md#bow) and record both internal and radiated signals. These parameter values are experimental settings. The following trial has not been run.

## Controlled trial

Traverse 165–185–165 Hz in 4 s. Compare zero, nominal and double coupling with the same radiation filter and a fixed detuned doublet.

### Distinguish locking from a fixed doublet

For the initial 175 Hz proxy set Q = 25 and an effective modal mass of 0.08 kg. Use a dimensionless port shape of 0.05 as nominal and apply the same coefficient on force and return velocity. Use a 0.25 m/s bow at 0.6 N. Move the stop to target the test frequency using L = c/(2f). For the doublet control sum two independent tones separated by 2 Hz. Track the displacement envelope of the active string as well as the microphone dip. Repeat with Q = 15 and 40 as a sensitivity check.

## What would disprove the explanation?

Track modulation depth, beat rate and signed work near the dip. Reject a wolf attribution if the dip is unchanged after disconnecting mechanical return.

## Regression checks

Replay the dry reference from the repository root with `cargo run --release --offline --locked --manifest-path shared/voices/Cargo.toml -- VCL 43 0.72` (raw mono f32le, 48 kHz, redirect to an audio pipe). Retain the unmodified probe for comparison. Apply the [single-note gates](../../docs/disclosure/I-074/protocol.md#single-note-gates) and test the control below before adopting a change. Verify the steady reference pitch separately from any deliberate bend.

## Prior work to compare

- [US 5512705, claim 1](../../docs/disclosure/I-074/prior-art.md#us5512705) — A reciprocating vibration loop uses delay-period memory and delay-ratio memory to partition delay according to pitch and excitation location. Distinguish a moving contact force from reading an already computed vibration at another location.
- [US 5587548, claim 1](../../docs/disclosure/I-074/prior-art.md#us5587548) — A pitch-related filtered delay loop is excited using one part of a resonator response. Another part acts on the output. Compare two-way loading with the same resonator applied only after synthesis.
- [US 5578780, claim 1](../../docs/disclosure/I-074/prior-art.md#us5578780) — Detected and designated pitch drive real-time delay correction from an initial delay. Measure pitch without closing a tuning correction loop around the candidate.

[Digital Waveguide Bowed String](https://www.dsprelated.com/freebooks/pasp/Digital_Waveguide_Bowed_String.html) · [Two Resonance Guitar Bridge](https://www.dsprelated.com/freebooks/pasp/Two_Resonance_Guitar_Bridge.html) · [Search scope and open questions](../../docs/disclosure/I-074/prior-art.md)
