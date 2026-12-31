# Melodica · Breath sharing during clustered key entry

**MLD · I-074 · Research proposal** · [Original plan](DESIGN.md) · [Source](voice.rs) · [I-067 software DOI](https://doi.org/10.5281/zenodo.25824537) · [All designs](../../docs/disclosure/I-074/)

## Implemented baseline

[Current solver](../../shared/voices/src/pipe.rs) · The free-reed driver uses a 1870.0 Hz formant and 0.019 s smoothing time. Bore pressure feeds back into flow. The oscillator sets pitch in this version, so onset and fingering predictions need an independent solver.

At MIDI 64, 48 kHz and touch 0.72, the [archived probe](../../docs/disclosure/I-059/results.csv) measured peak 0.163271, first-second RMS -20.556358 dBFS and spectral centroid 443.251700 Hz. These describe a synthesized note.

The closest [equal-input comparison](../../docs/disclosure/I-074/identity.csv) across three test notes was Baritone saxophone (BSX) at MIDI 60 with absolute cosine 0.98410118. This is a digital stress input, possibly outside the acoustic range. Use it to check for copied output, not to rank realism.

## Proposed mechanism

Put one inlet resistance before the melodica chamber. Integrate valve-specific flow and return the common pressure to the active reeds.

Use the [flow equations and initialization](../../docs/disclosure/I-074/protocol.md#flow) and record both internal and radiated signals. These parameter values are experimental settings. The following trial has not been run.

## Controlled trial

Hold one key and open 0, 2 or 4 others together at 250 ms. Vary inlet resistance by a factor of two. Repeat with fixed chamber pressure.

## What would disprove the explanation?

Measure first-key flow fraction and drop in level. Reject a change in the first valve’s flow under a fixed pressure difference and identical valve state.

## Regression checks

Replay the dry reference from the repository root with `cargo run --release --offline --locked --manifest-path shared/voices/Cargo.toml -- MLD 64 0.72` (raw mono f32le, 48 kHz, redirect to an audio pipe). Retain the unmodified probe for comparison. Apply the [single-note gates](../../docs/disclosure/I-074/protocol.md#single-note-gates) and test the control below before adopting a change. Verify the steady reference pitch separately from any deliberate bend.

## Prior work to compare

- [US 5286913, claims 1–2](../../docs/disclosure/I-074/prior-art.md#us5286913) — Player variation controls a time-varying loop filter. Excitation also responds to delayed output. Claim 2 includes lip or mouth sensing. Distinguish a prescribed filter sweep from a pressure or impedance change at the source.
- [US 5290969, claim 1](../../docs/disclosure/I-074/prior-art.md#us5290969) — Simultaneous excitation of multiple loops with potentially unequal delays, using operating data and feedback from at least one loop. Several pitched elements can exchange energy. Trace the work received by each passive element before attributing any change to coupling.
- [US 5192825, claim 1](../../docs/disclosure/I-074/prior-art.md#us5192825) — Noise independent of performance information is combined inside a delay loop whose return contributes to excitation. Remove the noise term and test whether pressure feedback alone still explains onset or decay.

[Single Reed Instruments](https://www.dsprelated.com/freebooks/pasp/Single_Reed_Instruments.html) · [State Space Modal Synthesis](https://www.dsprelated.com/freebooks/pasp/State_Space_Modal_Synthesis.html) · [Search scope and open questions](../../docs/disclosure/I-074/prior-art.md)
