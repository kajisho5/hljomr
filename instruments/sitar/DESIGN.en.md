# Sitar · A moving jawari contact and a passive string

**SIT · I-074 · Research proposal** · [Original plan](DESIGN.md) · [Source](voice.rs) · [I-067 software DOI](https://doi.org/10.5281/zenodo.25824829) · [All designs](../../docs/disclosure/I-074/)

## Implemented baseline

[Current solver](../../shared/voices/src/struck.rs) · Release point 0.127 of the length, stiffness control 6.2e-05, course offset 0.0 cents and buzz control 6.7. The string uses a finite pulse and damped partials.

At MIDI 55, 48 kHz and touch 0.72, the [archived probe](../../docs/disclosure/I-059/results.csv) measured peak 0.265654, first-second RMS -25.699421 dBFS and spectral centroid 515.947438 Hz. These describe a synthesized note.

The closest [equal-input comparison](../../docs/disclosure/I-074/identity.csv) across three test notes was Electric guitar (EGT) at MIDI 60 with absolute cosine 0.89520497. This is a digital stress input, possibly outside the acoustic range. Use it to check for copied output, not to rank realism.

## Proposed mechanism

Sample the curved bridge at 16 stations with clearance g(x)=g0+x²/(2R). Sum unilateral forces into the speaking modes and drive a separately damped sympathetic course only through bridge velocity.

Use the [pluck equations and initialization](../../docs/disclosure/I-074/protocol.md#pluck) and record both internal and radiated signals. These parameter values are experimental settings. The following trial has not been run.

## Controlled trial

Cross radii 40 and 80 mm with the passive course open or damped. Repeat with 32 stations and a flat noncontact control.

### Measure a contact front

Use an 18 mm bridge segment and a 0.05 mm minimum gap. Place stations at cell centres and weight each force by its cell length so doubling the count does not double stiffness. Use a 1 mm pluck at 0.127 of the speaking length. Tune one passive course to the second partial, then shift it by 20 cents for a held-out test. Report the force-weighted mean station in millimetres only when contact force is positive. Compare the full model against distributed barrier contact in [Bilbao et al., section 6](https://arxiv.org/abs/1405.2589).

## What would disprove the explanation?

Measure the centroid of active contact locations and 2–8 kHz decay in 50 ms bins. Reject energy in the isolated passive course or a trend reversed by mesh refinement.

## Regression checks

Replay the dry reference from the repository root with `cargo run --release --offline --locked --manifest-path shared/voices/Cargo.toml -- SIT 55 0.72` (raw mono f32le, 48 kHz, redirect to an audio pipe). Retain the unmodified probe for comparison. Apply the [single-note gates](../../docs/disclosure/I-074/protocol.md#single-note-gates) and test the control below before adopting a change. Verify the steady reference pitch separately from any deliberate bend.

## Prior work to compare

- [US 5777255, claims 1–2](../../docs/disclosure/I-074/prior-art.md#us5777255) — A resonator-dependent excitation pulse passes through a trigger-dependent filter into a filtered delay-line model. A dependent claim uses collision velocity. Resolve force during contact and log mechanical work. Compare against a fixed impulse at equal energy.
- [US 5157216, claim 1](../../docs/disclosure/I-074/prior-art.md#us5157216) — A deterministic component is combined with periodically gated high-frequency noise synchronized to pitch. Log physical event times. Compare their interval distribution with a periodic gate.
- [US 5512705, claim 1](../../docs/disclosure/I-074/prior-art.md#us5512705) — A reciprocating vibration loop uses delay-period memory and delay-ratio memory to partition delay according to pitch and excitation location. Distinguish a moving contact force from reading an already computed vibration at another location.

[Ideal Plucked String](https://www.dsprelated.com/freebooks/pasp/Ideal_Plucked_String.html) · [Two Resonance Guitar Bridge](https://www.dsprelated.com/freebooks/pasp/Two_Resonance_Guitar_Bridge.html) · [Search scope and open questions](../../docs/disclosure/I-074/prior-art.md)
