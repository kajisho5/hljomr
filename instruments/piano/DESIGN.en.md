# Piano · Where does a silent key’s energy come from?

**PNO · I-074 · Research proposal** · [Original plan](PLAN.md) · [Source](physics/src/lib.rs) · [I-067 software DOI](https://doi.org/10.5281/zenodo.25824796) · [All designs](../../docs/disclosure/I-074/)

## Implemented baseline

The dedicated physical engine has an optional velocity-dependent felt loss. At MIDI 60 and strength 0.85, going from 0 to 0.18 loss changed RMS by −0.1697684 dB in the [eight-pair probe](../../docs/disclosure/I-059/felt.csv). This does not identify a sympathetic string. The plugin and its presets are outside this test.

## Proposed mechanism

Use separate C4 and C5 string groups on the same bridge. Record signed string-to-bridge work and board return for each group. A silent key lifts its damper with exactly zero hammer impulse. Clone the state immediately before a second C4 strike.

Use the [hammer equations and initialization](../../docs/disclosure/I-074/protocol.md#hammer) and record both internal and radiated signals. These parameter values are experimental settings. The following trial has not been run.

## Controlled trial

Play C4 at strengths 0.36 and 0.85. Cross silent C5 held or released with pedal up or down. Release C4 at 350 ms, repeat at 430 ms, then compare disconnected C5 and a board-only path at the same microphone.

### Separate an octave from a second partial

Use A4 = 440 Hz, fixed lid, dry mono output, one unchanged velocity observation point, no listener or room stage. Lift C5 at −150 ms in the held cases, strike at 0 and 430 ms and release at 350 and 780 ms. Store the bridge and individual string states at 429 ms. Replay from this state without the second impulse to isolate the residual. For a second control detune only the passive C5 group by +12 cents. Compare internal modal energies against the microphone band. A 500 ms spectrum near 523 Hz alone cannot distinguish coincident sources.

## What would disprove the explanation?

Integrate C5 string energy for 500 ms after final release, separately from radiation near twice C4. Reject attribution to C5 if only the microphone band changes. With the pedal already fully down, an extra silent lift must not inject work.

## Regression checks

Run [the felt probe](physics/examples/felt.py) and retain the existing reference as a separate path. Check all eight pairs for finite peaks below full scale and non-identical responses. Include pedal-down release and repeated strikes. Never infer an improvement from a level change alone.

## Prior work to compare

- [US 5286915, claims 1, 7–8](../../docs/disclosure/I-074/prior-art.md#us5286915) — A performer-operated control with acceleration sensing and integration to velocity. Dependent claims add a string loop, excitation and position integration. Supply the hammer trajectory as test data. Keep acquisition hardware separate from the simulation.
- [US 5290969, claim 1](../../docs/disclosure/I-074/prior-art.md#us5290969) — Simultaneous excitation of multiple loops with potentially unequal delays, using operating data and feedback from at least one loop. Several pitched elements can exchange energy. Trace the work received by each passive element before attributing any change to coupling.
- [US 5777255, claims 1–2](../../docs/disclosure/I-074/prior-art.md#us5777255) — A resonator-dependent excitation pulse passes through a trigger-dependent filter into a filtered delay-line model. A dependent claim uses collision velocity. Resolve force during contact and log mechanical work. Compare against a fixed impulse at equal energy.
- [US 5403969, claim 1](../../docs/disclosure/I-074/prior-art.md#us5403969) — Key-on and key-off plus other performance data select different filter coefficients in a driven feedback loop. Test a continuous damper force with intermediate contact states and measure residual vibration.

[Piano Hammer Modeling](https://www.dsprelated.com/freebooks/pasp/Piano_Hammer_Modeling.html) · [Coupled Piano Strings](https://www.dsprelated.com/freebooks/pasp/Coupled_Piano_Strings.html) · [Search scope and open questions](../../docs/disclosure/I-074/prior-art.md)
