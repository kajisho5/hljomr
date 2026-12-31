# Shakuhachi · Separating meri angle from head coverage

**SKH · I-074 · Research proposal** · [Original plan](DESIGN.md) · [Source](voice.rs) · [I-067 software DOI](https://doi.org/10.5281/zenodo.25824831) · [All designs](../../docs/disclosure/I-074/)

## Implemented baseline

[Current solver](../../shared/voices/src/pipe.rs) · The jet driver uses a 1460.0 Hz formant and 0.031 s smoothing time. Bore pressure feeds back into flow. The oscillator sets pitch in this version, so onset and fingering predictions need an independent solver.

At MIDI 62, 48 kHz and touch 0.72, the [archived probe](../../docs/disclosure/I-059/results.csv) measured peak 0.240821, first-second RMS -20.269970 dBFS and spectral centroid 442.135612 Hz. These describe a synthesized note.

The closest [equal-input comparison](../../docs/disclosure/I-074/identity.csv) across three test notes was Pipe organ (ORG) at MIDI 72 with absolute cosine 0.96854695. This is a digital stress input, possibly outside the acoustic range. Use it to check for copied output, not to rank realism.

## Proposed mechanism

Map head tilt to two independent controls, effective opening area and jet offset at the edge. Apply the area to mouth-end impedance and the offset to the jet splitting law.

Use the [flow equations and initialization](../../docs/disclosure/I-074/protocol.md#flow) and record both internal and radiated signals. These parameter values are experimental settings. The following trial has not been run.

## Controlled trial

Sweep −10 to +10 degrees. Test area alone from 70 to 100%, offset alone over ±0.5 jet widths, both, and neither. Keep the same supply pressure.

### Trace the two paths of a head movement

Use nominal edge distance 10 mm, area 80 mm² and jet half-width 0.5 mm. Map tilt linearly to the stated area and offset intervals. For each measured observable y form y_both − y_area − y_offset + y_fixed at equal tilt. Compute the contrast separately on the two branches. Estimate breath power from the residual after masking fitted partials. Check whether the sign survives halving the ramp speed before associating it with posture.

## What would disprove the explanation?

Measure cents and residual nonharmonic power on the return sweep. Reject a pitch change produced solely by an imposed note-number bend.

## Regression checks

Replay the dry reference from the repository root with `cargo run --release --offline --locked --manifest-path shared/voices/Cargo.toml -- SKH 62 0.72` (raw mono f32le, 48 kHz, redirect to an audio pipe). Retain the unmodified probe for comparison. Apply the [single-note gates](../../docs/disclosure/I-074/protocol.md#single-note-gates) and test the control below before adopting a change. Verify the steady reference pitch separately from any deliberate bend.

## Prior work to compare

- [US 5286913, claims 1–2](../../docs/disclosure/I-074/prior-art.md#us5286913) — Player variation controls a time-varying loop filter. Excitation also responds to delayed output. Claim 2 includes lip or mouth sensing. Distinguish a prescribed filter sweep from a pressure or impedance change at the source.
- [US 6284965, claim 1](../../docs/disclosure/I-074/prior-art.md#us6284965) — An acoustic tube uses a pitch-related filtered delay loop and an IIR response truncated after a predetermined sample count. Measure inlet pressure and outgoing power separately. For the proposed modal loads use stable poles and retain the tail.
- [US 5192825, claim 1](../../docs/disclosure/I-074/prior-art.md#us5192825) — Noise independent of performance information is combined inside a delay loop whose return contributes to excitation. Remove the noise term and test whether pressure feedback alone still explains onset or decay.

[Flutes Recorders Pipe Organs](https://www.dsprelated.com/freebooks/pasp/Flutes_Recorders_Pipe_Organs.html) · [State Space Modal Synthesis](https://www.dsprelated.com/freebooks/pasp/State_Space_Modal_Synthesis.html) · [Search scope and open questions](../../docs/disclosure/I-074/prior-art.md)
