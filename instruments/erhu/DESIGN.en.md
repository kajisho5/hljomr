# Erhu · Reversal of the bow between the strings

**ERH · I-074 · Research proposal** · [Original plan](DESIGN.md) · [Source](voice.rs) · [I-067 software DOI](https://doi.org/10.5281/zenodo.25824428) · [All designs](../../docs/disclosure/I-074/)

## Implemented baseline

[Current solver](../../shared/voices/src/bow.rs) · Bow contact fraction 0.133, friction control 1.695, body and air resonances 785.0 and 435.0 Hz. The active string sees passive open-string modes through the bridge.

At MIDI 62, 48 kHz and touch 0.72, the [archived probe](../../docs/disclosure/I-059/results.csv) measured peak 0.405995, first-second RMS -21.123084 dBFS and spectral centroid 1426.813625 Hz. These describe a synthesized note.

The closest [equal-input comparison](../../docs/disclosure/I-074/identity.csv) across three test notes was Melodica (MLD) at MIDI 72 with absolute cosine 0.44667860. This is a digital stress input, possibly outside the acoustic range. Use it to check for copied output, not to rank realism.

## Proposed mechanism

A signed hair displacement x selects the D or A string through positive parts of x−g and −x−g. Couple both bridge forces to a skin mode and retain its velocity through zero.

Use the [bow equations and initialization](../../docs/disclosure/I-074/protocol.md#bow) and record both internal and radiated signals. These parameter values are experimental settings. The following trial has not been run.

## Controlled trial

Reverse ±1 mm in 20 and 80 ms with g = 0.15 mm. Repeat with the skin return disconnected and a constant total-force crossfade.

### Distinguish a hair gap from a volume crossfade

For a first load calibration use 500 N/m effective transverse stiffness and gaps of 0.15 mm on both sides. Let the signed displacement move linearly from +1 to −1 mm during the crossing. The analytical no-contact interval is 15% of the crossing time before endpoint smoothing. Report commanded load and actual slipping intervals separately. Repeat with the 785 Hz body mode replaced by a rigid termination and with the same radiated filter retained.

## What would disprove the explanation?

Record the interval of zero normal load and old-string energy 100 ms later. Reject simultaneous positive loads at positive clearance.

## Regression checks

Replay the dry reference from the repository root with `cargo run --release --offline --locked --manifest-path shared/voices/Cargo.toml -- ERH 62 0.72` (raw mono f32le, 48 kHz, redirect to an audio pipe). Retain the unmodified probe for comparison. Apply the [single-note gates](../../docs/disclosure/I-074/protocol.md#single-note-gates) and test the control below before adopting a change. Verify the steady reference pitch separately from any deliberate bend.

## Prior work to compare

- [US 5290969, claim 1](../../docs/disclosure/I-074/prior-art.md#us5290969) — Simultaneous excitation of multiple loops with potentially unequal delays, using operating data and feedback from at least one loop. Several pitched elements can exchange energy. Trace the work received by each passive element before attributing any change to coupling.
- [US 5512705, claim 1](../../docs/disclosure/I-074/prior-art.md#us5512705) — A reciprocating vibration loop uses delay-period memory and delay-ratio memory to partition delay according to pitch and excitation location. Distinguish a moving contact force from reading an already computed vibration at another location.
- [US 5781461, claim 1](../../docs/disclosure/I-074/prior-art.md#us5781461) — Two delay readers, a crossfade and controller coordinate a legato transition between positions. Track the continuity of stored displacement and velocity during changes in geometry.

[Digital Waveguide Bowed String](https://www.dsprelated.com/freebooks/pasp/Digital_Waveguide_Bowed_String.html) · [Two Resonance Guitar Bridge](https://www.dsprelated.com/freebooks/pasp/Two_Resonance_Guitar_Bridge.html) · [Search scope and open questions](../../docs/disclosure/I-074/prior-art.md)
