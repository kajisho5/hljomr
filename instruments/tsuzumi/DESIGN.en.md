# Kotsuzumi · Cord squeeze before and after impact

**TZM · I-074 · Research proposal** · [Original plan](DESIGN.md) · [Source](voice.rs) · [I-067 software DOI](https://doi.org/10.5281/zenodo.25824938) · [All designs](../../docs/disclosure/I-074/)

## Implemented baseline

[Current solver](../../shared/voices/src/struck.rs) · The membrane model uses 0.65 ms contact and a decay parameter of 0.28 s. The second oscillator exchanges velocity with the first. It is a reduced representation of a coupled structure.

At MIDI 63, 48 kHz and touch 0.72, the [archived probe](../../docs/disclosure/I-059/results.csv) measured peak 0.443105, first-second RMS -24.551699 dBFS and spectral centroid 480.977918 Hz. These describe a synthesized note.

The closest [equal-input comparison](../../docs/disclosure/I-074/identity.csv) across three test notes was Talking drum (TKD) at MIDI 72 with absolute cosine 0.36738911. This is a digital stress input, possibly outside the acoustic range. Use it to check for copied output, not to rank realism.

## Proposed mechanism

Use two skin modes, two air compliances and a neck inertance. Apply one change of cord length to both tensions and log the work done against the current skin deflection.

Use the [impact equations and initialization](../../docs/disclosure/I-074/protocol.md#impact) and record both internal and radiated signals. These parameter values are experimental settings. The following trial has not been run.

## Controlled trial

Ramp tension by 12% over 30 ms starting −50, 0 or +50 ms relative to impact. Repeat with the neck blocked and with a matched output pitch glide.

### Separate waist transit from cord tension

Start with front and back modes at 320 and 350 Hz, effective areas 25 cm² each, and two 150 mL half volumes. Represent the waist by an effective length of 40 mm and area of 2 cm². Use opposite outward normals consistently. Evaluate changing tension as a multiplier of stiffness, logging ½q²Δk for each mode. Hold the squeeze for 120 ms, then undo it in 30 ms. Repeat with static higher tension before impact. A pure shift of the recorded waveform cannot reproduce the differential pressure trace.

## What would disprove the explanation?

Compare pitch during the first 100 ms and the rear-to-front velocity ratio. Reject a rear response when both mechanical and air links are removed.

## Regression checks

Replay the dry reference from the repository root with `cargo run --release --offline --locked --manifest-path shared/voices/Cargo.toml -- TZM 63 0.72` (raw mono f32le, 48 kHz, redirect to an audio pipe). Retain the unmodified probe for comparison. Apply the [single-note gates](../../docs/disclosure/I-074/protocol.md#single-note-gates) and test the control below before adopting a change. Check modal frequencies directly. A MIDI label alone does not establish a perceived pitch.

## Prior work to compare

- [US 5777255, claims 1–2](../../docs/disclosure/I-074/prior-art.md#us5777255) — A resonator-dependent excitation pulse passes through a trigger-dependent filter into a filtered delay-line model. A dependent claim uses collision velocity. Resolve force during contact and log mechanical work. Compare against a fixed impulse at equal energy.
- [US 12793682, claim 10](../../docs/disclosure/I-074/prior-art.md#us12793682) — A percussion kit mounts an actuator externally across a gap from the vibrating surface and drives it with an electrical signal representing percussion performance sound. A numerical contact patch does not describe this hardware. Recheck when integrating actuators.
- [US 5317104, claim 1](../../docs/disclosure/I-074/prior-art.md#us5317104) — Noise is split into bands, tapered with decaying and constant portions, recombined and spatially convolved with a dry signal. Check the decay before adding a room response. Do not credit the hall with energy transfer inside the instrument.

[Percussion Instruments](https://www.dsprelated.com/freebooks/pasp/Percussion_Instruments.html) · [State Space Modal Synthesis](https://www.dsprelated.com/freebooks/pasp/State_Space_Modal_Synthesis.html) · [Search scope and open questions](../../docs/disclosure/I-074/prior-art.md)
