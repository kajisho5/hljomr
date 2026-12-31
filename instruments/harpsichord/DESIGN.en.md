# Harpsichord · A jack that must clear the string on return

**HPS · I-074 · Research proposal** · [Original plan](DESIGN.md) · [Source](voice.rs) · [I-067 software DOI](https://doi.org/10.5281/zenodo.25824494) · [All designs](../../docs/disclosure/I-074/)

## Implemented baseline

[Current solver](../../shared/voices/src/struck.rs) · Release point 0.078 of the length, stiffness control 4.2e-05, course offset 2.5 cents and buzz control 0.0. The string uses a finite pulse and damped partials.

At MIDI 60, 48 kHz and touch 0.72, the [archived probe](../../docs/disclosure/I-059/results.csv) measured peak 0.320121, first-second RMS -23.166077 dBFS and spectral centroid 900.283470 Hz. These describe a synthesized note.

The closest [equal-input comparison](../../docs/disclosure/I-074/identity.csv) across three test notes was Banjo (BNJ) at MIDI 72 with absolute cosine 0.76745021. This is a digital stress input, possibly outside the acoustic range. Use it to check for copied output, not to rank realism.

## Proposed mechanism

Track jack height, tongue angle and plectrum deflection. Release at the geometric crossing. Allow backward rotation only during descent and log the spring return.

Use the [pluck equations and initialization](../../docs/disclosure/I-074/protocol.md#pluck) and record both internal and radiated signals. These parameter values are experimental settings. The following trial has not been run.

## Controlled trial

At constant jack speed use half, nominal and double plectrum stiffness. Lower the key at 400 ms with the tongue free and then locked.

## What would disprove the explanation?

Measure release displacement and return impulse relative to the first. Reject a second pluck from a freely clearing tongue or missing double strike with an obstructed return.

## Regression checks

Replay the dry reference from the repository root with `cargo run --release --offline --locked --manifest-path shared/voices/Cargo.toml -- HPS 60 0.72` (raw mono f32le, 48 kHz, redirect to an audio pipe). Retain the unmodified probe for comparison. Apply the [single-note gates](../../docs/disclosure/I-074/protocol.md#single-note-gates) and test the control below before adopting a change. Verify the steady reference pitch separately from any deliberate bend.

## Prior work to compare

- [US 5403969, claim 1](../../docs/disclosure/I-074/prior-art.md#us5403969) — Key-on and key-off plus other performance data select different filter coefficients in a driven feedback loop. Test a continuous damper force with intermediate contact states and measure residual vibration.
- [US 5512705, claim 1](../../docs/disclosure/I-074/prior-art.md#us5512705) — A reciprocating vibration loop uses delay-period memory and delay-ratio memory to partition delay according to pitch and excitation location. Distinguish a moving contact force from reading an already computed vibration at another location.
- [US 5777255, claims 1–2](../../docs/disclosure/I-074/prior-art.md#us5777255) — A resonator-dependent excitation pulse passes through a trigger-dependent filter into a filtered delay-line model. A dependent claim uses collision velocity. Resolve force during contact and log mechanical work. Compare against a fixed impulse at equal energy.

[Ideal Plucked String](https://www.dsprelated.com/freebooks/pasp/Ideal_Plucked_String.html) · [Piano Hammer Modeling](https://www.dsprelated.com/freebooks/pasp/Piano_Hammer_Modeling.html) · [Search scope and open questions](../../docs/disclosure/I-074/prior-art.md)
