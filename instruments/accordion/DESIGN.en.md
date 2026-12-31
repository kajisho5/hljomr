# Accordion · Reversing bellows without a retrigger

**ACC · I-074 · Research proposal** · [Original plan](DESIGN.md) · [Source](voice.rs) · [I-067 software DOI](https://doi.org/10.5281/zenodo.25823780) · [All designs](../../docs/disclosure/I-074/)

## Implemented baseline

[Current solver](../../shared/voices/src/pipe.rs) · The free-reed driver uses a 1630.0 Hz formant and 0.015 s smoothing time. Bore pressure feeds back into flow. The oscillator sets pitch in this version, so onset and fingering predictions need an independent solver.

At MIDI 65, 48 kHz and touch 0.72, the [archived probe](../../docs/disclosure/I-059/results.csv) measured peak 0.200915, first-second RMS -21.022759 dBFS and spectral centroid 493.948264 Hz. These describe a synthesized note.

The closest [equal-input comparison](../../docs/disclosure/I-074/identity.csv) across three test notes was Melodica (MLD) at MIDI 48 with absolute cosine 0.84486182. This is a digital stress input, possibly outside the acoustic range. Use it to check for copied output, not to rank realism.

## Proposed mechanism

Drive opposite reed valves from signed bellows pressure. Retain tongue displacement and velocity after the valve shuts. Use separate valve and reed time constants.

Use the [flow equations and initialization](../../docs/disclosure/I-074/protocol.md#flow) and record both internal and radiated signals. These parameter values are experimental settings. The following trial has not been run.

## Controlled trial

Reverse pressure over 20, 100 and 300 ms on a held key. Compare a reset-on-zero model and a valve locked shut on one side.

## What would disprove the explanation?

Record envelope crossing time and minimum power between directions. Reject a new attack injected at exactly zero pressure and zero stored energy.

## Regression checks

Replay the dry reference from the repository root with `cargo run --release --offline --locked --manifest-path shared/voices/Cargo.toml -- ACC 65 0.72` (raw mono f32le, 48 kHz, redirect to an audio pipe). Retain the unmodified probe for comparison. Apply the [single-note gates](../../docs/disclosure/I-074/protocol.md#single-note-gates) and test the control below before adopting a change. Verify the steady reference pitch separately from any deliberate bend.

## Prior work to compare

- [US 5286913, claims 1–2](../../docs/disclosure/I-074/prior-art.md#us5286913) — Player variation controls a time-varying loop filter. Excitation also responds to delayed output. Claim 2 includes lip or mouth sensing. Distinguish a prescribed filter sweep from a pressure or impedance change at the source.
- [US 5290969, claim 1](../../docs/disclosure/I-074/prior-art.md#us5290969) — Simultaneous excitation of multiple loops with potentially unequal delays, using operating data and feedback from at least one loop. Several pitched elements can exchange energy. Trace the work received by each passive element before attributing any change to coupling.
- [US 5192825, claim 1](../../docs/disclosure/I-074/prior-art.md#us5192825) — Noise independent of performance information is combined inside a delay loop whose return contributes to excitation. Remove the noise term and test whether pressure feedback alone still explains onset or decay.

[Single Reed Instruments](https://www.dsprelated.com/freebooks/pasp/Single_Reed_Instruments.html) · [State Space Modal Synthesis](https://www.dsprelated.com/freebooks/pasp/State_Space_Modal_Synthesis.html) · [Search scope and open questions](../../docs/disclosure/I-074/prior-art.md)
