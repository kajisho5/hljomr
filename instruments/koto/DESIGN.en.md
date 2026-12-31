# Koto · Slip memory at a movable bridge

**KTO · I-074 · Research proposal** · [Original plan](DESIGN.md) · [Source](voice.rs) · [I-067 software DOI](https://doi.org/10.5281/zenodo.25824524) · [All designs](../../docs/disclosure/I-074/)

## Implemented baseline

[Current solver](../../shared/voices/src/struck.rs) · Release point 0.096 of the length, stiffness control 0.00031, course offset 0.0 cents and buzz control 0.62. The string uses a finite pulse and damped partials.

At MIDI 57, 48 kHz and touch 0.72, the [archived probe](../../docs/disclosure/I-059/results.csv) measured peak 0.295069, first-second RMS -21.699493 dBFS and spectral centroid 589.032414 Hz. These describe a synthesized note.

The closest [equal-input comparison](../../docs/disclosure/I-074/identity.csv) across three test notes was Electric bass (EBS) at MIDI 48 with absolute cosine 0.81960218. This is a digital stress input, possibly outside the acoustic range. Use it to check for copied output, not to rank realism.

## Proposed mechanism

Split the string at the ji. For each span of length L, add sqrt(L²+h²)−L to its extension. Transfer rest length between spans only while the larger-to-smaller tension ratio exceeds exp(μθ), conserving total rest length.

Use the [pluck equations and initialization](../../docs/disclosure/I-074/protocol.md#pluck) and record both internal and radiated signals. These parameter values are experimental settings. The following trial has not been run.

## Controlled trial

At 200 ms press the short span 0, 5 or 10 mm and return in 120 ms. Compare μθ = 0 and 0.12 at matched peak pitch.

### Fit the two return paths

Use a 0.75 m speaking span and a 0.25 m span behind the bridge, initially 50 N each, EA = 10 kN. Choose line density to match the target pitch on the speaking span. Press the midpoint of the short span, using two half-length segments for the extra length. At every step compute the two trial tensions and compare the larger with the smaller. If their ratio exceeds exp(μθ), shift unstretched length toward the high-tension side until equality, using bisection. Track sliding distance and frictional work. Run the displacement test first, then adjust the maximum displacement for a matched-pitch comparison. Use a separate 1 mm/s sweep with a static equilibrium solve for the reversible limit.

## What would disprove the explanation?

Plot sounding-side cents against left displacement on both branches. Reject a persistent loop with friction and all other losses removed in the quasistatic limit.

## Regression checks

Replay the dry reference from the repository root with `cargo run --release --offline --locked --manifest-path shared/voices/Cargo.toml -- KTO 57 0.72` (raw mono f32le, 48 kHz, redirect to an audio pipe). Retain the unmodified probe for comparison. Apply the [single-note gates](../../docs/disclosure/I-074/protocol.md#single-note-gates) and test the control below before adopting a change. Verify the steady reference pitch separately from any deliberate bend.

## Prior work to compare

- [US 5781461, claim 1](../../docs/disclosure/I-074/prior-art.md#us5781461) — Two delay readers, a crossfade and controller coordinate a legato transition between positions. Track the continuity of stored displacement and velocity during changes in geometry.
- [US 5512705, claim 1](../../docs/disclosure/I-074/prior-art.md#us5512705) — A reciprocating vibration loop uses delay-period memory and delay-ratio memory to partition delay according to pitch and excitation location. Distinguish a moving contact force from reading an already computed vibration at another location.
- [US 5578780, claim 1](../../docs/disclosure/I-074/prior-art.md#us5578780) — Detected and designated pitch drive real-time delay correction from an initial delay. Measure pitch without closing a tuning correction loop around the candidate.

[Ideal Plucked String](https://www.dsprelated.com/freebooks/pasp/Ideal_Plucked_String.html) · [Two Resonance Guitar Bridge](https://www.dsprelated.com/freebooks/pasp/Two_Resonance_Guitar_Bridge.html) · [Search scope and open questions](../../docs/disclosure/I-074/prior-art.md)
