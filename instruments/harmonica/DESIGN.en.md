# Harmonica · Bend from two opposing reeds

**HCA · I-074 · Research proposal** · [Original plan](DESIGN.md) · [Source](voice.rs) · [I-067 software DOI](https://doi.org/10.5281/zenodo.25824470) · [All designs](../../docs/disclosure/I-074/)

## Implemented baseline

[Current solver](../../shared/voices/src/pipe.rs) · The free-reed driver uses a 2210.0 Hz formant and 0.012 s smoothing time. Bore pressure feeds back into flow. The oscillator sets pitch in this version, so onset and fingering predictions need an independent solver.

At MIDI 67, 48 kHz and touch 0.72, the [archived probe](../../docs/disclosure/I-059/results.csv) measured peak 0.175461, first-second RMS -20.705574 dBFS and spectral centroid 672.991859 Hz. These describe a synthesized note.

The closest [equal-input comparison](../../docs/disclosure/I-074/identity.csv) across three test notes was Melodica (MLD) at MIDI 48 with absolute cosine 0.96410852. This is a digital stress input, possibly outside the acoustic range. Use it to check for copied output, not to rank realism.

## Proposed mechanism

Couple blow and draw tongues of opposite opening polarity to one oral compliance C=V/(ρc²). Integrate each tongue velocity even when its port closes.

Use the [flow equations and initialization](../../docs/disclosure/I-074/protocol.md#flow) and record both internal and radiated signals. These parameter values are experimental settings. The following trial has not been run.

## Controlled trial

Sweep oral volume 30–90–30 mL over 2 s under a fixed draw. Lock each tongue in turn and repeat at the same mean flow.

### Keep the inactive tongue moving

Choose test resonances 392 and 440 Hz with Q values 20 and 25, aperture areas 0.8 mm² at rest and opposite opening directions. Use −600 Pa for the draw trial. Connect the oral compliance through a 25 mm duct of 20 mm² area. To match mean flow in the locked-tongue control adjust a parallel static leak and report its conductance. Plot pressure against tongue velocity for each cycle. If the leak cannot match the flow, report the comparison as unmatched.

## What would disprove the explanation?

Plot both tongue spectra and pitch against cavity pressure. Reject a bend reproduced by changing only the target oscillator frequency.

## Regression checks

Replay the dry reference from the repository root with `cargo run --release --offline --locked --manifest-path shared/voices/Cargo.toml -- HCA 67 0.72` (raw mono f32le, 48 kHz, redirect to an audio pipe). Retain the unmodified probe for comparison. Apply the [single-note gates](../../docs/disclosure/I-074/protocol.md#single-note-gates) and test the control below before adopting a change. Verify the steady reference pitch separately from any deliberate bend.

## Prior work to compare

- [US 5286913, claims 1–2](../../docs/disclosure/I-074/prior-art.md#us5286913) — Player variation controls a time-varying loop filter. Excitation also responds to delayed output. Claim 2 includes lip or mouth sensing. Distinguish a prescribed filter sweep from a pressure or impedance change at the source.
- [US 5290969, claim 1](../../docs/disclosure/I-074/prior-art.md#us5290969) — Simultaneous excitation of multiple loops with potentially unequal delays, using operating data and feedback from at least one loop. Several pitched elements can exchange energy. Trace the work received by each passive element before attributing any change to coupling.
- [US 5192825, claim 1](../../docs/disclosure/I-074/prior-art.md#us5192825) — Noise independent of performance information is combined inside a delay loop whose return contributes to excitation. Remove the noise term and test whether pressure feedback alone still explains onset or decay.

[Single Reed Instruments](https://www.dsprelated.com/freebooks/pasp/Single_Reed_Instruments.html) · [State Space Modal Synthesis](https://www.dsprelated.com/freebooks/pasp/State_Space_Modal_Synthesis.html) · [Search scope and open questions](../../docs/disclosure/I-074/prior-art.md)
