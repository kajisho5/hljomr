# Hichiriki · Embai pitch bend with fixed fingering

**HCK · I-074 · Research proposal** · [Original plan](DESIGN.md) · [Source](voice.rs) · [I-067 software DOI](https://doi.org/10.5281/zenodo.25824472) · [All designs](../../docs/disclosure/I-074/)

## Implemented baseline

[Current solver](../../shared/voices/src/pipe.rs) · The double-reed driver uses a 1660.0 Hz formant and 0.018 s smoothing time. Bore pressure feeds back into flow. The oscillator sets pitch in this version, so onset and fingering predictions need an independent solver.

At MIDI 67, 48 kHz and touch 0.72, the [archived probe](../../docs/disclosure/I-059/results.csv) measured peak 0.184608, first-second RMS -20.991853 dBFS and spectral centroid 729.428479 Hz. These describe a synthesized note.

The closest [equal-input comparison](../../docs/disclosure/I-074/identity.csv) across three test notes was Oboe (OBO) at MIDI 48 with absolute cosine 0.98373889. This is a digital stress input, possibly outside the acoustic range. Use it to check for copied output, not to rank realism.

## Proposed mechanism

Shorten both active reed blades with insertion depth. Separate their bending stiffness from the static gap caused by lip load. Retain the cone impedance at the same fingering.

Use the [flow equations and initialization](../../docs/disclosure/I-074/protocol.md#flow) and record both internal and radiated signals. These parameter values are experimental settings. The following trial has not been run.

## Controlled trial

Move insertion by −1, 0 and +1 mm at 0.8 and 1.2 times reference pressure. Repeat with either stiffness or gap fixed.

## What would disprove the explanation?

Measure continuous cents change and pressure at oscillation loss. Reject a bend created by quantized note switches or by changing only output gain.

## Regression checks

Replay the dry reference from the repository root with `cargo run --release --offline --locked --manifest-path shared/voices/Cargo.toml -- HCK 67 0.72` (raw mono f32le, 48 kHz, redirect to an audio pipe). Retain the unmodified probe for comparison. Apply the [single-note gates](../../docs/disclosure/I-074/protocol.md#single-note-gates) and test the control below before adopting a change. Verify the steady reference pitch separately from any deliberate bend.

## Prior work to compare

- [US 5286913, claims 1–2](../../docs/disclosure/I-074/prior-art.md#us5286913) — Player variation controls a time-varying loop filter. Excitation also responds to delayed output. Claim 2 includes lip or mouth sensing. Distinguish a prescribed filter sweep from a pressure or impedance change at the source.
- [US 6284965, claim 1](../../docs/disclosure/I-074/prior-art.md#us6284965) — An acoustic tube uses a pitch-related filtered delay loop and an IIR response truncated after a predetermined sample count. Measure inlet pressure and outgoing power separately. For the proposed modal loads use stable poles and retain the tail.
- [US 12802668, claim 1](../../docs/disclosure/I-074/prior-art.md#us12802668) — A physical reed uses laminated plastic sheets with a specified stretch direction, elastic anisotropy and longitudinal alignment. A scalar or distributed compliance model does not specify how to manufacture a laminate. Separate reed construction from the flow solver.

[Single Reed Instruments](https://www.dsprelated.com/freebooks/pasp/Single_Reed_Instruments.html) · [State Space Modal Synthesis](https://www.dsprelated.com/freebooks/pasp/State_Space_Modal_Synthesis.html) · [Search scope and open questions](../../docs/disclosure/I-074/prior-art.md)
