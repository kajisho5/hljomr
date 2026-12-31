# Snare drum · Wire chatter tied to the bottom skin

**SNR · I-074 · Research proposal** · [Original plan](DESIGN.md) · [Source](voice.rs) · [I-067 software DOI](https://doi.org/10.5281/zenodo.25824837) · [All designs](../../docs/disclosure/I-074/)

## Implemented baseline

[Current solver](../../shared/voices/src/struck.rs) · The membrane model uses 0.37 ms contact and a decay parameter of 0.24 s. The second oscillator exchanges velocity with the first. It is a reduced representation of a coupled structure.

At MIDI 56, 48 kHz and touch 0.72, the [archived probe](../../docs/disclosure/I-059/results.csv) measured peak 0.439167, first-second RMS -27.468759 dBFS and spectral centroid 1499.659154 Hz. These describe a synthesized note.

The closest [equal-input comparison](../../docs/disclosure/I-074/identity.csv) across three test notes was Conga (CNG) at MIDI 48 with absolute cosine 0.32886362. This is a digital stress input, possibly outside the acoustic range. Use it to check for copied output, not to rank realism.

## Proposed mechanism

Project the lower skin onto eight locations along each of four tensioned wires. Apply equal and opposite unilateral reactions. Feed the lower skin from the upper one through cavity pressure.

Use the [impact equations and initialization](../../docs/disclosure/I-074/protocol.md#impact) and record both internal and radiated signals. These parameter values are experimental settings. The following trial has not been run.

## Controlled trial

Strike at 1 and 3 m/s with 0, 0.2 and 0.5 mm gaps. Compare detached wires and a noise burst matched to the first 20 ms.

### Check the wires against a silent control

Use four 0.28 m wires with fundamental frequencies of 160, 165, 170 and 175 Hz. Place contact points at fractions j/9 for j = 1…8, then use j/17 for j = 1…16. Normalize distributed stiffness by contact length. Start the heads at 190 and 260 Hz for the first two-mode check. Count one event per transition into compression per location. Merge consecutive simultaneous events into clusters within 0.25 ms before comparing resolutions. Full wire and membrane contact is established work, including [Bilbao et al., section 8](https://arxiv.org/abs/1405.2589).

## What would disprove the explanation?

Measure last impact time and 2–10 kHz energy after 100 ms. Reject impacts at strictly positive separation or a wire contribution with the wires removed.

## Regression checks

Replay the dry reference from the repository root with `cargo run --release --offline --locked --manifest-path shared/voices/Cargo.toml -- SNR 56 0.72` (raw mono f32le, 48 kHz, redirect to an audio pipe). Retain the unmodified probe for comparison. Apply the [single-note gates](../../docs/disclosure/I-074/protocol.md#single-note-gates) and test the control below before adopting a change. Check modal frequencies directly. A MIDI label alone does not establish a perceived pitch.

## Prior work to compare

- [US 5157216, claim 1](../../docs/disclosure/I-074/prior-art.md#us5157216) — A deterministic component is combined with periodically gated high-frequency noise synchronized to pitch. Log physical event times. Compare their interval distribution with a periodic gate.
- [US 5777255, claims 1–2](../../docs/disclosure/I-074/prior-art.md#us5777255) — A resonator-dependent excitation pulse passes through a trigger-dependent filter into a filtered delay-line model. A dependent claim uses collision velocity. Resolve force during contact and log mechanical work. Compare against a fixed impulse at equal energy.
- [US 12793682, claim 10](../../docs/disclosure/I-074/prior-art.md#us12793682) — A percussion kit mounts an actuator externally across a gap from the vibrating surface and drives it with an electrical signal representing percussion performance sound. A numerical contact patch does not describe this hardware. Recheck when integrating actuators.

[Percussion Instruments](https://www.dsprelated.com/freebooks/pasp/Percussion_Instruments.html) · [State Space Modal Synthesis](https://www.dsprelated.com/freebooks/pasp/State_Space_Modal_Synthesis.html) · [Search scope and open questions](../../docs/disclosure/I-074/prior-art.md)
