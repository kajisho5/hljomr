# Shamisen · Sawari from a remote string

**SHM · I-074 · Research proposal** · [Original plan](DESIGN.md) · [Source](voice.rs) · [I-067 software DOI](https://doi.org/10.5281/zenodo.25824821) · [All designs](../../docs/disclosure/I-074/)

## Implemented baseline

[Current solver](../../shared/voices/src/struck.rs) · Release point 0.075 of the length, stiffness control 0.00018, course offset 0.0 cents and buzz control 7.2. The string uses a finite pulse and damped partials.

At MIDI 50, 48 kHz and touch 0.72, the [archived probe](../../docs/disclosure/I-059/results.csv) measured peak 0.252628, first-second RMS -31.459741 dBFS and spectral centroid 510.051632 Hz. These describe a synthesized note.

The closest [equal-input comparison](../../docs/disclosure/I-074/identity.csv) across three test notes was Biwa (BWA) at MIDI 48 with absolute cosine 0.84015005. This is a digital stress input, possibly outside the acoustic range. Use it to check for copied output, not to rank realism.

## Proposed mechanism

Apply unilateral contact near the nut of the lowest string. Drive that string either directly or by the bridge on a higher-string stroke. Send bridge power into a skin mode.

Use the [pluck equations and initialization](../../docs/disclosure/I-074/protocol.md#pluck) and record both internal and radiated signals. These parameter values are experimental settings. The following trial has not been run.

## Controlled trial

Set clearance to 0, 0.1 and 0.3 mm at constant bachi excursion. Cross first-string damping with direct and indirect excitation.

### Distinguish a nut buzz from a membrane transient

Place a 3 mm contact strip 8 mm from the nut, divide it into six cells, then twelve. Use 1 mm bachi displacement at 7.5% of string length. Tune an upper test string one octave higher and keep it mechanically separate except at the bridge. Compare early high-band energy before the first possible reflected return with 50–250 ms energy. Preserve membrane excitation when locking the lowest string. Test with the baseline scalar buzz coefficient set to zero to avoid two copies of the transient.

## What would disprove the explanation?

Count contacts and compare high-band skin velocity with the first string locked. Reject a sawari component independent of both clearance and first-string motion.

## Regression checks

Replay the dry reference from the repository root with `cargo run --release --offline --locked --manifest-path shared/voices/Cargo.toml -- SHM 50 0.72` (raw mono f32le, 48 kHz, redirect to an audio pipe). Retain the unmodified probe for comparison. Apply the [single-note gates](../../docs/disclosure/I-074/protocol.md#single-note-gates) and test the control below before adopting a change. Verify the steady reference pitch separately from any deliberate bend.

## Prior work to compare

- [US 5777255, claims 1–2](../../docs/disclosure/I-074/prior-art.md#us5777255) — A resonator-dependent excitation pulse passes through a trigger-dependent filter into a filtered delay-line model. A dependent claim uses collision velocity. Resolve force during contact and log mechanical work. Compare against a fixed impulse at equal energy.
- [US 5157216, claim 1](../../docs/disclosure/I-074/prior-art.md#us5157216) — A deterministic component is combined with periodically gated high-frequency noise synchronized to pitch. Log physical event times. Compare their interval distribution with a periodic gate.
- [US 5512705, claim 1](../../docs/disclosure/I-074/prior-art.md#us5512705) — A reciprocating vibration loop uses delay-period memory and delay-ratio memory to partition delay according to pitch and excitation location. Distinguish a moving contact force from reading an already computed vibration at another location.

[Ideal Plucked String](https://www.dsprelated.com/freebooks/pasp/Ideal_Plucked_String.html) · [Two Resonance Guitar Bridge](https://www.dsprelated.com/freebooks/pasp/Two_Resonance_Guitar_Bridge.html) · [Search scope and open questions](../../docs/disclosure/I-074/prior-art.md)
