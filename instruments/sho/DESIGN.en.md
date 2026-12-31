# Shō · A held pipe as a pressure probe

**SHO · I-074 · Research proposal** · [Original plan](DESIGN.md) · [Source](voice.rs) · [I-067 software DOI](https://doi.org/10.5281/zenodo.25824826) · [All designs](../../docs/disclosure/I-074/)

## Implemented baseline

[Current solver](../../shared/voices/src/pipe.rs) · The free-reed driver uses a 2530.0 Hz formant and 0.044 s smoothing time. Bore pressure feeds back into flow. The oscillator sets pitch in this version, so onset and fingering predictions need an independent solver.

At MIDI 72, 48 kHz and touch 0.72, the [archived probe](../../docs/disclosure/I-059/results.csv) measured peak 0.262593, first-second RMS -18.793732 dBFS and spectral centroid 629.822344 Hz. These describe a synthesized note.

The closest [equal-input comparison](../../docs/disclosure/I-074/identity.csv) across three test notes was Reed organ (ROR) at MIDI 48 with absolute cosine 0.96829182. This is a digital stress input, possibly outside the acoustic range. Use it to check for copied output, not to rank realism.

## Proposed mechanism

Represent each reed by a signed opening and its own pipe pressure. Subtract all branch flows from one chamber supply. Keep pipe states alive when the player changes breath direction.

Use the [flow equations and initialization](../../docs/disclosure/I-074/protocol.md#flow) and record both internal and radiated signals. These parameter values are experimental settings. The following trial has not been run.

## Controlled trial

Hold one pipe for 400 ms, add two then four, then release the additions in reverse order. Repeat with independent pressure sources adjusted to the same solo level.

### Distinguish a chamber from a compressor

Use five test pipes at 440, 494, 554, 659 and 740 Hz and a 120 mL common volume. These are bench resonances. Start with a 600 Pa supply through 2 × 10⁶ Pa·s/m³ resistance. Set branch areas to 1 mm² for the first trial. Add branches in pairs at 400 and 650 ms. Keep the pressure port before any signal multiplier. Reverse supply polarity over 80 ms in a second run and compare branch order after restoring the initial pressure. Change the opening order without changing total area as a symmetry check.

## What would disprove the explanation?

Measure the first pipe’s pressure dip and cents shift before the new pipes reach steady state. Reject a shared gain effect that changes no branch flow.

## Regression checks

Replay the dry reference from the repository root with `cargo run --release --offline --locked --manifest-path shared/voices/Cargo.toml -- SHO 72 0.72` (raw mono f32le, 48 kHz, redirect to an audio pipe). Retain the unmodified probe for comparison. Apply the [single-note gates](../../docs/disclosure/I-074/protocol.md#single-note-gates) and test the control below before adopting a change. Verify the steady reference pitch separately from any deliberate bend.

## Prior work to compare

- [US 5286913, claims 1–2](../../docs/disclosure/I-074/prior-art.md#us5286913) — Player variation controls a time-varying loop filter. Excitation also responds to delayed output. Claim 2 includes lip or mouth sensing. Distinguish a prescribed filter sweep from a pressure or impedance change at the source.
- [US 5290969, claim 1](../../docs/disclosure/I-074/prior-art.md#us5290969) — Simultaneous excitation of multiple loops with potentially unequal delays, using operating data and feedback from at least one loop. Several pitched elements can exchange energy. Trace the work received by each passive element before attributing any change to coupling.
- [US 5192825, claim 1](../../docs/disclosure/I-074/prior-art.md#us5192825) — Noise independent of performance information is combined inside a delay loop whose return contributes to excitation. Remove the noise term and test whether pressure feedback alone still explains onset or decay.

[Single Reed Instruments](https://www.dsprelated.com/freebooks/pasp/Single_Reed_Instruments.html) · [State Space Modal Synthesis](https://www.dsprelated.com/freebooks/pasp/State_Space_Modal_Synthesis.html) · [Search scope and open questions](../../docs/disclosure/I-074/prior-art.md)
