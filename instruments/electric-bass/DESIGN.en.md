# Electric bass · A moving sequence of fret collisions

**EBS · I-074 · Research proposal** · [Original plan](DESIGN.md) · [Source](voice.rs) · [I-067 software DOI](https://doi.org/10.5281/zenodo.25824366) · [All designs](../../docs/disclosure/I-074/)

## Implemented baseline

[Current solver](../../shared/voices/src/struck.rs) · Release point 0.165 of the length, stiffness control 0.00026, course offset 0.0 cents and buzz control 1.65. The string uses a finite pulse and damped partials.

At MIDI 33, 48 kHz and touch 0.72, the [archived probe](../../docs/disclosure/I-059/results.csv) measured peak 0.260797, first-second RMS -21.614613 dBFS and spectral centroid 110.788941 Hz. These describe a synthesized note.

The closest [equal-input comparison](../../docs/disclosure/I-074/identity.csv) across three test notes was Concert zither (ZTH) at MIDI 72 with absolute cosine 0.89963580. This is a digital stress input, possibly outside the acoustic range. Use it to check for copied output, not to rank realism.

## Proposed mechanism

For each fret use its measured or assumed clearance from the rest string and the modal displacement at that coordinate. Store the ordered list of first touches.

Use the [pluck equations and initialization](../../docs/disclosure/I-074/protocol.md#pluck) and record both internal and radiated signals. These parameter values are experimental settings. The following trial has not been run.

## Controlled trial

Release the E1 string from 3 mm displacement with fret-12 actions of 1, 2 and 3 mm. Compare a single equivalent stop and a contact-free run.

## What would disprove the explanation?

Compare collision count by fret and high-band energy over 80 ms. Reject buzz caused by simultaneous artificial contact at every fret.

## Regression checks

Replay the dry reference from the repository root with `cargo run --release --offline --locked --manifest-path shared/voices/Cargo.toml -- EBS 33 0.72` (raw mono f32le, 48 kHz, redirect to an audio pipe). Retain the unmodified probe for comparison. Apply the [single-note gates](../../docs/disclosure/I-074/protocol.md#single-note-gates) and test the control below before adopting a change. Verify the steady reference pitch separately from any deliberate bend.

## Prior work to compare

- [US 5777255, claims 1–2](../../docs/disclosure/I-074/prior-art.md#us5777255) — A resonator-dependent excitation pulse passes through a trigger-dependent filter into a filtered delay-line model. A dependent claim uses collision velocity. Resolve force during contact and log mechanical work. Compare against a fixed impulse at equal energy.
- [US 5157216, claim 1](../../docs/disclosure/I-074/prior-art.md#us5157216) — A deterministic component is combined with periodically gated high-frequency noise synchronized to pitch. Log physical event times. Compare their interval distribution with a periodic gate.
- [US 5512705, claim 1](../../docs/disclosure/I-074/prior-art.md#us5512705) — A reciprocating vibration loop uses delay-period memory and delay-ratio memory to partition delay according to pitch and excitation location. Distinguish a moving contact force from reading an already computed vibration at another location.

[Ideal Plucked String](https://www.dsprelated.com/freebooks/pasp/Ideal_Plucked_String.html) · [Two Resonance Guitar Bridge](https://www.dsprelated.com/freebooks/pasp/Two_Resonance_Guitar_Bridge.html) · [Search scope and open questions](../../docs/disclosure/I-074/prior-art.md)
