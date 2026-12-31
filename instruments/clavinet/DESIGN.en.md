# Clavinet · Rubber contact and yarn muting

**CLV · I-074 · Research proposal** · [Original plan](DESIGN.md) · [Source](voice.rs) · [I-067 software DOI](https://doi.org/10.5281/zenodo.25824281) · [All designs](../../docs/disclosure/I-074/)

## Implemented baseline

[Current solver](../../shared/voices/src/struck.rs) · Release point 0.089 of the length, stiffness control 9e-05, course offset 0.0 cents and buzz control 1.95. The string uses a finite pulse and damped partials.

At MIDI 57, 48 kHz and touch 0.72, the [archived probe](../../docs/disclosure/I-059/results.csv) measured peak 0.355727, first-second RMS -28.152385 dBFS and spectral centroid 557.064266 Hz. These describe a synthesized note.

The closest [equal-input comparison](../../docs/disclosure/I-074/identity.csv) across three test notes was Clavichord (CVD) at MIDI 48 with absolute cosine 0.83624706. This is a digital stress input, possibly outside the acoustic range. Use it to check for copied output, not to rank realism.

## Proposed mechanism

Track compression between rubber tip, string and anvil. Constrain the speaking segment only while the contact is closed. Apply localized yarn damping to the returning segment.

Use the [pluck equations and initialization](../../docs/disclosure/I-074/protocol.md#pluck) and record both internal and radiated signals. These parameter values are experimental settings. The following trial has not been run.

## Controlled trial

Cross tip stiffness factors 0.5, 1 and 2 with yarn present or removed. Use the same stroke and release after 300 ms.

## What would disprove the explanation?

Measure time to full contact and first 100 ms energy after release. Reject damping of the sounding segment before it reaches the yarn.

## Regression checks

Replay the dry reference from the repository root with `cargo run --release --offline --locked --manifest-path shared/voices/Cargo.toml -- CLV 57 0.72` (raw mono f32le, 48 kHz, redirect to an audio pipe). Retain the unmodified probe for comparison. Apply the [single-note gates](../../docs/disclosure/I-074/protocol.md#single-note-gates) and test the control below before adopting a change. Verify the steady reference pitch separately from any deliberate bend.

## Prior work to compare

- [US 5403969, claim 1](../../docs/disclosure/I-074/prior-art.md#us5403969) — Key-on and key-off plus other performance data select different filter coefficients in a driven feedback loop. Test a continuous damper force with intermediate contact states and measure residual vibration.
- [US 5512705, claim 1](../../docs/disclosure/I-074/prior-art.md#us5512705) — A reciprocating vibration loop uses delay-period memory and delay-ratio memory to partition delay according to pitch and excitation location. Distinguish a moving contact force from reading an already computed vibration at another location.
- [US 5777255, claims 1–2](../../docs/disclosure/I-074/prior-art.md#us5777255) — A resonator-dependent excitation pulse passes through a trigger-dependent filter into a filtered delay-line model. A dependent claim uses collision velocity. Resolve force during contact and log mechanical work. Compare against a fixed impulse at equal energy.

[Ideal Plucked String](https://www.dsprelated.com/freebooks/pasp/Ideal_Plucked_String.html) · [Piano Hammer Modeling](https://www.dsprelated.com/freebooks/pasp/Piano_Hammer_Modeling.html) · [Search scope and open questions](../../docs/disclosure/I-074/prior-art.md)
