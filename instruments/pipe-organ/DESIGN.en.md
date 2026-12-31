# Pipe organ · A held pipe during chord entry

**ORG · I-074 · Research proposal** · [Original plan](DESIGN.md) · [Source](voice.rs) · [I-067 software DOI](https://doi.org/10.5281/zenodo.25824784) · [All designs](../../docs/disclosure/I-074/)

## Implemented baseline

[Current solver](../../shared/voices/src/pipe.rs) · The jet driver uses a 960.0 Hz formant and 0.036 s smoothing time. Bore pressure feeds back into flow. The oscillator sets pitch in this version, so onset and fingering predictions need an independent solver.

At MIDI 60, 48 kHz and touch 0.72, the [archived probe](../../docs/disclosure/I-059/results.csv) measured peak 0.161729, first-second RMS -20.246321 dBFS and spectral centroid 280.186024 Hz. These describe a synthesized note.

The closest [equal-input comparison](../../docs/disclosure/I-074/identity.csv) across three test notes was Bass flute (BFL) at MIDI 72 with absolute cosine 0.98977819. This is a digital stress input, possibly outside the acoustic range. Use it to check for copied output, not to rank realism.

## Proposed mechanism

Feed three flue pipes from a finite wind chest with valve-dependent inlet flows. Integrate supply minus total consumption and preserve each jet delay.

Use the [flow equations and initialization](../../docs/disclosure/I-074/protocol.md#flow) and record both internal and radiated signals. These parameter values are experimental settings. The following trial has not been run.

## Controlled trial

Hold one pipe for 400 ms, then open the other two together or 25 ms apart. Compare regulated and finite supplies at equal initial pressure.

## What would disprove the explanation?

Measure the held pipe’s minimum level, chest pressure and new-pipe starting order. Reject a pressure dip with an ideal prescribed source.

## Regression checks

Replay the dry reference from the repository root with `cargo run --release --offline --locked --manifest-path shared/voices/Cargo.toml -- ORG 60 0.72` (raw mono f32le, 48 kHz, redirect to an audio pipe). Retain the unmodified probe for comparison. Apply the [single-note gates](../../docs/disclosure/I-074/protocol.md#single-note-gates) and test the control below before adopting a change. Verify the steady reference pitch separately from any deliberate bend.

## Prior work to compare

- [US 5286913, claims 1–2](../../docs/disclosure/I-074/prior-art.md#us5286913) — Player variation controls a time-varying loop filter. Excitation also responds to delayed output. Claim 2 includes lip or mouth sensing. Distinguish a prescribed filter sweep from a pressure or impedance change at the source.
- [US 5290969, claim 1](../../docs/disclosure/I-074/prior-art.md#us5290969) — Simultaneous excitation of multiple loops with potentially unequal delays, using operating data and feedback from at least one loop. Several pitched elements can exchange energy. Trace the work received by each passive element before attributing any change to coupling.
- [US 5403969, claim 1](../../docs/disclosure/I-074/prior-art.md#us5403969) — Key-on and key-off plus other performance data select different filter coefficients in a driven feedback loop. Test a continuous damper force with intermediate contact states and measure residual vibration.

[Flutes Recorders Pipe Organs](https://www.dsprelated.com/freebooks/pasp/Flutes_Recorders_Pipe_Organs.html) · [State Space Modal Synthesis](https://www.dsprelated.com/freebooks/pasp/State_Space_Modal_Synthesis.html) · [Search scope and open questions](../../docs/disclosure/I-074/prior-art.md)
