# Sousaphone · Forward bell versus a bent path

**SUS · I-074 · Research proposal** · [Original plan](DESIGN.md) · [Source](voice.rs) · [I-067 software DOI](https://doi.org/10.5281/zenodo.25824856) · [All designs](../../docs/disclosure/I-074/)

## Implemented baseline

[Current solver](../../shared/voices/src/pipe.rs) · The lip driver uses a 448.0 Hz formant and 0.024 s smoothing time. Bore pressure feeds back into flow. The oscillator sets pitch in this version, so onset and fingering predictions need an independent solver.

At MIDI 38, 48 kHz and touch 0.72, the [archived probe](../../docs/disclosure/I-059/results.csv) measured peak 0.071044, first-second RMS -28.567157 dBFS and spectral centroid 102.541332 Hz. These describe a synthesized note.

The closest [equal-input comparison](../../docs/disclosure/I-074/identity.csv) across three test notes was French horn (HRN) at MIDI 72 with absolute cosine 0.99797949. This is a digital stress input, possibly outside the acoustic range. Use it to check for copied output, not to rank realism.

## Proposed mechanism

Keep the acoustic path fixed. Evaluate the bell aperture as weighted patches with path delays to each listener. Rotate only the bell normal for the second pass.

Use the [flow equations and initialization](../../docs/disclosure/I-074/protocol.md#flow) and record both internal and radiated signals. These parameter values are experimental settings. The following trial has not been run.

## Controlled trial

At 3 m measure 0, 45 and 90 degrees in bands around 125, 500 and 2000 Hz. Repeat with a monopole of equal total radiated power.

## What would disprove the explanation?

Measure angular contrast by band and invariance of lip motion. Reject angle-dependent source energy introduced by receiver weighting.

## Regression checks

Replay the dry reference from the repository root with `cargo run --release --offline --locked --manifest-path shared/voices/Cargo.toml -- SUS 38 0.72` (raw mono f32le, 48 kHz, redirect to an audio pipe). Retain the unmodified probe for comparison. Apply the [single-note gates](../../docs/disclosure/I-074/protocol.md#single-note-gates) and test the control below before adopting a change. Verify the steady reference pitch separately from any deliberate bend.

## Prior work to compare

- [US 6284965, claim 1](../../docs/disclosure/I-074/prior-art.md#us6284965) — An acoustic tube uses a pitch-related filtered delay loop and an IIR response truncated after a predetermined sample count. Measure inlet pressure and outgoing power separately. For the proposed modal loads use stable poles and retain the tail.
- [US 12770606, claim 1](../../docs/disclosure/I-074/prior-art.md#us12770606) — Binaural and transaural processing of reverberation feeds a dipole loudspeaker alongside a separate direct speaker. Test at the dry radiation ports. Revisit the speaker chain if a physical playback system is added.
- [US 4984276, claim 1](../../docs/disclosure/I-074/prior-art.md#us4984276) — Digital reverberation through lossy paired delay paths and scattering at junctions, including a junction with at least three ends. Keep the radiation and room paths separate. A branched acoustic model alone is not the entire claim.

[Brasses](https://www.dsprelated.com/freebooks/pasp/Brasses.html) · [State Space Modal Synthesis](https://www.dsprelated.com/freebooks/pasp/State_Space_Modal_Synthesis.html) · [Search scope and open questions](../../docs/disclosure/I-074/prior-art.md)
