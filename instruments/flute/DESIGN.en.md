# Flute · Different thresholds on the way up and down

**FLT · I-074 · Research proposal** · [Original plan](DESIGN.md) · [Source](voice.rs) · [I-067 software DOI](https://doi.org/10.5281/zenodo.25824447) · [All designs](../../docs/disclosure/I-074/)

## Implemented baseline

[Current solver](../../shared/voices/src/pipe.rs) · The jet driver uses a 1820.0 Hz formant and 0.018 s smoothing time. Bore pressure feeds back into flow. The oscillator sets pitch in this version, so onset and fingering predictions need an independent solver.

At MIDI 72, 48 kHz and touch 0.72, the [archived probe](../../docs/disclosure/I-059/results.csv) measured peak 0.164292, first-second RMS -20.333420 dBFS and spectral centroid 555.020585 Hz. These describe a synthesized note.

The closest [equal-input comparison](../../docs/disclosure/I-074/identity.csv) across three test notes was Alto flute (AFL) at MIDI 72 with absolute cosine 0.98796945. This is a digital stress input, possibly outside the acoustic range. Use it to check for copied output, not to rank realism.

## Proposed mechanism

Convect a small transverse perturbation across the embouchure and split flow at the edge using the delayed displacement. Retain the current bore modes across the sweep reversal.

Use the [flow equations and initialization](../../docs/disclosure/I-074/protocol.md#flow) and record both internal and radiated signals. These parameter values are experimental settings. The following trial has not been run.

## Controlled trial

Cross 8, 10 and 12 mm paths with a 10–45–10 m/s jet ramp over 4 s. Repeat at half sweep speed and with imposed oscillator pitch disabled.

## What would disprove the explanation?

Measure transition and return speeds for the second register. Reject a claimed hysteresis loop that collapses as sweep speed approaches zero.

## Regression checks

Replay the dry reference from the repository root with `cargo run --release --offline --locked --manifest-path shared/voices/Cargo.toml -- FLT 72 0.72` (raw mono f32le, 48 kHz, redirect to an audio pipe). Retain the unmodified probe for comparison. Apply the [single-note gates](../../docs/disclosure/I-074/protocol.md#single-note-gates) and test the control below before adopting a change. Verify the steady reference pitch separately from any deliberate bend.

## Prior work to compare

- [US 5286913, claims 1–2](../../docs/disclosure/I-074/prior-art.md#us5286913) — Player variation controls a time-varying loop filter. Excitation also responds to delayed output. Claim 2 includes lip or mouth sensing. Distinguish a prescribed filter sweep from a pressure or impedance change at the source.
- [US 6284965, claim 1](../../docs/disclosure/I-074/prior-art.md#us6284965) — An acoustic tube uses a pitch-related filtered delay loop and an IIR response truncated after a predetermined sample count. Measure inlet pressure and outgoing power separately. For the proposed modal loads use stable poles and retain the tail.
- [US 5192825, claim 1](../../docs/disclosure/I-074/prior-art.md#us5192825) — Noise independent of performance information is combined inside a delay loop whose return contributes to excitation. Remove the noise term and test whether pressure feedback alone still explains onset or decay.

[Flutes Recorders Pipe Organs](https://www.dsprelated.com/freebooks/pasp/Flutes_Recorders_Pipe_Organs.html) · [State Space Modal Synthesis](https://www.dsprelated.com/freebooks/pasp/State_Space_Modal_Synthesis.html) · [Search scope and open questions](../../docs/disclosure/I-074/prior-art.md)
