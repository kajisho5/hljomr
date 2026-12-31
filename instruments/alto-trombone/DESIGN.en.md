# Alto trombone · The same slide error on a shorter bore

**ATB · I-074 · Research proposal** · [Original plan](DESIGN.md) · [Source](voice.rs) · [I-067 software DOI](https://doi.org/10.5281/zenodo.25824774) · [All designs](../../docs/disclosure/I-074/)

## Implemented baseline

[Current solver](../../shared/voices/src/pipe.rs) · The lip driver uses a 1080.0 Hz formant and 0.011 s smoothing time. Bore pressure feeds back into flow. The oscillator sets pitch in this version, so onset and fingering predictions need an independent solver.

At MIDI 60, 48 kHz and touch 0.72, the [archived probe](../../docs/disclosure/I-059/results.csv) measured peak 0.090800, first-second RMS -27.115435 dBFS and spectral centroid 403.654164 Hz. These describe a synthesized note.

The closest [equal-input comparison](../../docs/disclosure/I-074/identity.csv) across three test notes was Tenor trombone (TBN) at MIDI 48 with absolute cosine 0.99669862. This is a digital stress input, possibly outside the acoustic range. Use it to check for copied output, not to rank realism.

## Proposed mechanism

Add twice the signed slide-position error to the alto length. For each resonance compare the local slope with the ideal tube prediction −1200 log₂(1+2x/L).

Use the [flow equations and initialization](../../docs/disclosure/I-074/protocol.md#flow) and record both internal and radiated signals. These parameter values are experimental settings. The following trial has not been run.

## Controlled trial

Offset the slide by −3, 0 and +3 mm at resonances 3, 5 and 7. Repeat on a tenor with the same absolute offset.

## What would disprove the explanation?

Measure cents per millimetre and the remaining lip-induced correction. Reject a length-only model giving equal slopes at different acoustic lengths.

## Regression checks

Replay the dry reference from the repository root with `cargo run --release --offline --locked --manifest-path shared/voices/Cargo.toml -- ATB 60 0.72` (raw mono f32le, 48 kHz, redirect to an audio pipe). Retain the unmodified probe for comparison. Apply the [single-note gates](../../docs/disclosure/I-074/protocol.md#single-note-gates) and test the control below before adopting a change. Verify the steady reference pitch separately from any deliberate bend.

## Prior work to compare

- [US 5781461, claim 1](../../docs/disclosure/I-074/prior-art.md#us5781461) — Two delay readers, a crossfade and controller coordinate a legato transition between positions. Track the continuity of stored displacement and velocity during changes in geometry.
- [US 12818870, claim 1](../../docs/disclosure/I-074/prior-art.md#us12818870) — The duration of a first operation affects a following pitch transition between operators, with a longer first operation giving a longer transition. Hold the physical trajectory fixed while varying preceding dwell. Check whether any history effect comes from stored state or a programmed glide.
- [US 5578780, claim 1](../../docs/disclosure/I-074/prior-art.md#us5578780) — Detected and designated pitch drive real-time delay correction from an initial delay. Measure pitch without closing a tuning correction loop around the candidate.

[Brasses](https://www.dsprelated.com/freebooks/pasp/Brasses.html) · [State Space Modal Synthesis](https://www.dsprelated.com/freebooks/pasp/State_Space_Modal_Synthesis.html) · [Search scope and open questions](../../docs/disclosure/I-074/prior-art.md)
