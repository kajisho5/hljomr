# Violin · Bow transfer with a common bridge

**VLN · I-074 · Research proposal** · [Original plan](PLAN.md) · [Source](src/lib.rs) · [I-067 software DOI](https://doi.org/10.5281/zenodo.25824959) · [All designs](../../docs/disclosure/I-074/)

## Implemented baseline

The dedicated bowed-string engine uses a shared passive bridge with loading 0.003. For the [first archived open G stroke](../../docs/disclosure/I-059/violin.csv) at 48 kHz, 35 mm, 0.65 N and 0.32 m/s, the pitch error was +0.09645 cents. The 372 strokes include development cases.

## Proposed mechanism

Resolve one bow load into N cos²θ and N sin²θ on A and D. Solve each stick or slip state from its incident waves after subtracting one common bridge velocity. Retain both wave histories.

Use the [bow equations and initialization](../../docs/disclosure/I-074/protocol.md#bow) and record both internal and radiated signals. These parameter values are experimental settings. The following trial has not been run.

## Controlled trial

Transfer 0.65 N at 0.32 m/s in 20, 80 and 200 ms. Reverse direction at mid-transfer and compare independent bodies with the same force split.

### Conserve the prescribed normal force

Use the archived D4 and A4 string constants and 35 mm contact distance. Begin on A4 and start transfer to D4 at 250 ms, reaching π/2 at the end of the crossing. Use a separate sign-reversing velocity trial with a 5 ms linear transition centred at mid-transfer. Integrate N₁+N₂−N and also take its maximum absolute value so cancellation cannot hide overloading. Run both the existing 0.003 passive loading and a zero-loading case. Do not add a passive copy of a string which is already being bowed.

## What would disprove the explanation?

Track onset delay and old-string energy for 100 ms after lift. Reject any total load above N or a second application of the same bridge return.

## Regression checks

Repeat [all 372 strokes](measure.py). Require absolute pitch error below 6 cents, harmonic fraction above 0.8, RMS above −60 dBFS, tail below −5 dB relative to steady state and peak below one. Evaluate the transition separately.

## Prior work to compare

- [US 5290969, claim 1](../../docs/disclosure/I-074/prior-art.md#us5290969) — Simultaneous excitation of multiple loops with potentially unequal delays, using operating data and feedback from at least one loop. Several pitched elements can exchange energy. Trace the work received by each passive element before attributing any change to coupling.
- [US 5512705, claim 1](../../docs/disclosure/I-074/prior-art.md#us5512705) — A reciprocating vibration loop uses delay-period memory and delay-ratio memory to partition delay according to pitch and excitation location. Distinguish a moving contact force from reading an already computed vibration at another location.
- [US 5781461, claim 1](../../docs/disclosure/I-074/prior-art.md#us5781461) — Two delay readers, a crossfade and controller coordinate a legato transition between positions. Track the continuity of stored displacement and velocity during changes in geometry.

[Digital Waveguide Bowed String](https://www.dsprelated.com/freebooks/pasp/Digital_Waveguide_Bowed_String.html) · [Two Resonance Guitar Bridge](https://www.dsprelated.com/freebooks/pasp/Two_Resonance_Guitar_Bridge.html) · [Search scope and open questions](../../docs/disclosure/I-074/prior-art.md)
