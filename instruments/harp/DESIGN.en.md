# Concert harp · Pedal motion while neighbouring strings ring

**HRP · I-074 · Research proposal** · [Original plan](DESIGN.md) · [Source](voice.rs) · [I-067 software DOI](https://doi.org/10.5281/zenodo.25824504) · [All designs](../../docs/disclosure/I-074/)

## Implemented baseline

[Current solver](../../shared/voices/src/struck.rs) · Release point 0.33 of the length, stiffness control 4e-05, course offset 0.0 cents and buzz control 0.0. The string uses a finite pulse and damped partials.

At MIDI 60, 48 kHz and touch 0.72, the [archived probe](../../docs/disclosure/I-059/results.csv) measured peak 0.212695, first-second RMS -21.617221 dBFS and spectral centroid 322.714328 Hz. These describe a synthesized note.

The closest [equal-input comparison](../../docs/disclosure/I-074/identity.csv) across three test notes was Classical guitar (CGT) at MIDI 72 with absolute cosine 0.90305589. This is a digital stress input, possibly outside the acoustic range. Use it to check for copied output, not to rank realism.

## Proposed mechanism

Constrain a harp string at a rotating disc. Project displacement and momentum onto the new speaking span and keep a second state for the shortened length. Track work at the moving endpoint.

Use the [pluck equations and initialization](../../docs/disclosure/I-074/protocol.md#pluck) and record both internal and radiated signals. These parameter values are experimental settings. The following trial has not been run.

## Controlled trial

Raise by one semitone either before a pluck or 200 ms later using 10 and 40 ms ramps. Compare an instantaneous retune and a muted neighbour.

### Rebuild the speaking span without a reset

For a 0.80 m string and constant wave speed, the first estimate of the new speaking length is 0.80 × 2^(−1/12) m. Project the old field over both new subdomains using mass-weighted least squares. Include the work of changing the end constraint and report lost projection energy separately. Retain the first 16 modes per span, then 32. Switch the neighbouring bridge port off before attributing an isolated spike to a neighbour.

## What would disprove the explanation?

Measure switch peak, energy left in the short span and neighbour power after 300 ms. Reject new energy beyond disc work.

## Regression checks

Replay the dry reference from the repository root with `cargo run --release --offline --locked --manifest-path shared/voices/Cargo.toml -- HRP 60 0.72` (raw mono f32le, 48 kHz, redirect to an audio pipe). Retain the unmodified probe for comparison. Apply the [single-note gates](../../docs/disclosure/I-074/protocol.md#single-note-gates) and test the control below before adopting a change. Verify the steady reference pitch separately from any deliberate bend.

## Prior work to compare

- [US 5781461, claim 1](../../docs/disclosure/I-074/prior-art.md#us5781461) — Two delay readers, a crossfade and controller coordinate a legato transition between positions. Track the continuity of stored displacement and velocity during changes in geometry.
- [US 5512705, claim 1](../../docs/disclosure/I-074/prior-art.md#us5512705) — A reciprocating vibration loop uses delay-period memory and delay-ratio memory to partition delay according to pitch and excitation location. Distinguish a moving contact force from reading an already computed vibration at another location.
- [US 5578780, claim 1](../../docs/disclosure/I-074/prior-art.md#us5578780) — Detected and designated pitch drive real-time delay correction from an initial delay. Measure pitch without closing a tuning correction loop around the candidate.

[Ideal Plucked String](https://www.dsprelated.com/freebooks/pasp/Ideal_Plucked_String.html) · [Two Resonance Guitar Bridge](https://www.dsprelated.com/freebooks/pasp/Two_Resonance_Guitar_Bridge.html) · [Search scope and open questions](../../docs/disclosure/I-074/prior-art.md)
