# Biwa · Pitch change during a broad plectrum stroke

**BWA · I-074 · Research proposal** · [Original plan](DESIGN.md) · [Source](voice.rs) · [I-067 software DOI](https://doi.org/10.5281/zenodo.25824236) · [All designs](../../docs/disclosure/I-074/)

## Implemented baseline

[Current solver](../../shared/voices/src/struck.rs) · Release point 0.123 of the length, stiffness control 0.00022, course offset 0.0 cents and buzz control 4.4. The string uses a finite pulse and damped partials.

At MIDI 48, 48 kHz and touch 0.72, the [archived probe](../../docs/disclosure/I-059/results.csv) measured peak 0.296387, first-second RMS -26.977812 dBFS and spectral centroid 341.114160 Hz. These describe a synthesized note.

The closest [equal-input comparison](../../docs/disclosure/I-074/identity.csv) across three test notes was Concert zither (ZTH) at MIDI 60 with absolute cosine 0.89116373. This is a digital stress input, possibly outside the acoustic range. Use it to check for copied output, not to rank realism.

## Proposed mechanism

Represent the high fret and stopped string by two inclined segments. Sum their changes of length to update tension. Integrate contact over the finite bachi width.

Use the [pluck equations and initialization](../../docs/disclosure/I-074/protocol.md#pluck) and record both internal and radiated signals. These parameter values are experimental settings. The following trial has not been run.

## Controlled trial

Use stop depths 0, 2 and 4 mm at fixed strike velocity. Cross two bachi widths and repeat with tension held constant.

## What would disprove the explanation?

Measure last release time and first 100 ms pitch. Reject a depth-dependent tension shift in the frozen-tension control at fixed speaking length.

## Regression checks

Replay the dry reference from the repository root with `cargo run --release --offline --locked --manifest-path shared/voices/Cargo.toml -- BWA 48 0.72` (raw mono f32le, 48 kHz, redirect to an audio pipe). Retain the unmodified probe for comparison. Apply the [single-note gates](../../docs/disclosure/I-074/protocol.md#single-note-gates) and test the control below before adopting a change. Verify the steady reference pitch separately from any deliberate bend.

## Prior work to compare

- [US 5781461, claim 1](../../docs/disclosure/I-074/prior-art.md#us5781461) — Two delay readers, a crossfade and controller coordinate a legato transition between positions. Track the continuity of stored displacement and velocity during changes in geometry.
- [US 5512705, claim 1](../../docs/disclosure/I-074/prior-art.md#us5512705) — A reciprocating vibration loop uses delay-period memory and delay-ratio memory to partition delay according to pitch and excitation location. Distinguish a moving contact force from reading an already computed vibration at another location.
- [US 5578780, claim 1](../../docs/disclosure/I-074/prior-art.md#us5578780) — Detected and designated pitch drive real-time delay correction from an initial delay. Measure pitch without closing a tuning correction loop around the candidate.

[Ideal Plucked String](https://www.dsprelated.com/freebooks/pasp/Ideal_Plucked_String.html) · [Two Resonance Guitar Bridge](https://www.dsprelated.com/freebooks/pasp/Two_Resonance_Guitar_Bridge.html) · [Search scope and open questions](../../docs/disclosure/I-074/prior-art.md)
