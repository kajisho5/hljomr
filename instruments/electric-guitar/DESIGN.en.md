# Electric guitar · Pickup position in physical coordinates

**EGT · I-074 · Research proposal** · [Original plan](DESIGN.md) · [Source](voice.rs) · [I-067 software DOI](https://doi.org/10.5281/zenodo.25824408) · [All designs](../../docs/disclosure/I-074/)

## Implemented baseline

[Current solver](../../shared/voices/src/struck.rs) · Release point 0.125 of the length, stiffness control 0.0001, course offset 0.0 cents and buzz control 0.0. The string uses a finite pulse and damped partials.

At MIDI 55, 48 kHz and touch 0.72, the [archived probe](../../docs/disclosure/I-059/results.csv) measured peak 0.287418, first-second RMS -21.623182 dBFS and spectral centroid 473.415954 Hz. These describe a synthesized note.

The closest [equal-input comparison](../../docs/disclosure/I-074/identity.csv) across three test notes was Steel-string acoustic guitar (AGT) at MIDI 48 with absolute cosine 0.93457022. This is a digital stress input, possibly outside the acoustic range. Use it to check for copied output, not to rank realism.

## Proposed mechanism

Integrate string velocity over two 6 mm windows centred 0.08 and 0.24 open lengths from the bridge. Keep these distances fixed in millimetres after fretting.

Use the [pluck equations and initialization](../../docs/disclosure/I-074/protocol.md#pluck) and record both internal and radiated signals. These parameter values are experimental settings. The following trial has not been run.

## Controlled trial

Pluck A2 open and at fret 12. Compare fixed windows, normalized windows and reversed electrical polarity on one coil.

## What would disprove the explanation?

Compare partials 1–16 and the first cancellation frequency. Reject any change of mechanical string decay when only the observation polarity changes.

## Regression checks

Replay the dry reference from the repository root with `cargo run --release --offline --locked --manifest-path shared/voices/Cargo.toml -- EGT 55 0.72` (raw mono f32le, 48 kHz, redirect to an audio pipe). Retain the unmodified probe for comparison. Apply the [single-note gates](../../docs/disclosure/I-074/protocol.md#single-note-gates) and test the control below before adopting a change. Verify the steady reference pitch separately from any deliberate bend.

## Prior work to compare

- [US 5512705, claim 1](../../docs/disclosure/I-074/prior-art.md#us5512705) — A reciprocating vibration loop uses delay-period memory and delay-ratio memory to partition delay according to pitch and excitation location. Distinguish a moving contact force from reading an already computed vibration at another location.
- [US 4649783, claim 1](../../docs/disclosure/I-074/prior-art.md#us4649783) — Cyclic storage initialized at least partly randomly, combination of delayed values and selected write-back at a pitch-independent readout rate. Compare deterministic initial displacement with subsequent energy transfer. Do not count a different noise seed as a change in mechanism.

[Electric Guitars](https://www.dsprelated.com/freebooks/pasp/Electric_Guitars.html) · [Ideal Plucked String](https://www.dsprelated.com/freebooks/pasp/Ideal_Plucked_String.html) · [Search scope and open questions](../../docs/disclosure/I-074/prior-art.md)
