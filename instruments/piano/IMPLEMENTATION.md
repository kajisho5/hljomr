# Piano · Where does a silent key’s energy come from?

**PNO · I-075 · Proposed implementation 10/100** · [All assignments](../../docs/disclosure/I-075/) · [Execution contract](../../docs/disclosure/I-075/contract.md) · [Prior work](DESIGN.en.md#prior-work-to-compare)

## Start with the control

Start in [Piano](physics/src/lib.rs) at `Piano::keyboard`, `note_on`, `note_off`, `damper` and `process`. Preserve the [felt probe](physics/examples/felt.rs) and [eight reference pairs](../../docs/disclosure/I-059/felt.csv). Separate the dry control from the new two-course bench. The public note event cannot substitute for a damper-only movement. Implement that movement and the snapshot in the local bench first. No plugin, voicing preset, UI or 88-key stress change.

[Original plan](PLAN.md) · [Mechanism and experimental limits](DESIGN.en.md) · [Shared equations](../../docs/disclosure/I-074/protocol.md)

## Build a separate Rust experiment

Create `instruments/piano/physics/examples/i075_pno.rs` in the experiment branch. Use an example-local `State` for the following quantities. Start from rest unless the trial specifies a preparation. First write the limiting-case test below. Then implement the state transition and only then the observer.

**Mechanism.** Use separate C4 and C5 string groups on the same bridge. Record signed string-to-bridge work and board return for each group. A silent key lifts its damper with exactly zero hammer impulse. Clone the state immediately before a second C4 strike.

**State and update order.** Decode the first token as sustain pedal position and the second as silent C5 key state. Keep per-course q,v, damper compression, hammer momentum and board modes. Apply silent lift with no note_on, solve the C4 contact, scatter one bridge reaction per course. Snapshot the entire integrator including pending events and fork the second strike.

**Limiting-case test.** Silent lift alone adds no energy. Before 430 ms the replay forks coincide. A disconnected, initially quiet C5 has zero internal energy even when the mono octave band is strong.

## Run the comparisons

Play C4 at strengths 0.36 and 0.85. Cross silent C5 held or released with pedal up or down. Release C4 at 350 ms, repeat at 430 ms, then compare disconnected C5 and a board-only path at the same microphone.

Use A4 = 440 Hz, fixed lid, dry mono output, one unchanged velocity observation point, no listener or room stage. Lift C5 at −150 ms in the held cases, strike at 0 and 430 ms and release at 350 and 780 ms. Store the bridge and individual string states at 429 ms. Replay from this state without the second impulse to isolate the residual. For a second control detune only the passive C5 group by +12 cents. Compare internal modal energies against the microphone band. A 500 ms spectrum near 523 Hz alone cannot distinguish coincident sources.

| Case | `touch` | `dampers` |
| --- | --- | --- |
| PNO-01 | 0.36 | up_free |
| PNO-02 | 0.36 | up_held |
| PNO-03 | 0.36 | down_free |
| PNO-04 | 0.36 | down_held |
| PNO-05 | 0.85 | up_free |
| PNO-06 | 0.85 | up_held |
| PNO-07 | 0.85 | down_free |
| PNO-08 | 0.85 | down_held |

The table specifies primary inputs. For each applicable row also run the paired controls and refinements above. Log **`c5_J`, `bridge_J`, `octave_dB`** along with the common energy ledger. Preserve per-port traces before mixing. Record units, event windows and undefined values using the [report format](../../docs/disclosure/I-075/contract.md#results).

**Interpretation.** Integrate C5 string energy for 500 ms after final release, separately from radiation near twice C4. Reject attribution to C5 if only the microphone band changes. With the pedal already fully down, an extra silent lift must not inject work.

## Review and rollback

Run this now to retrieve the inputs and check the plan from the repository root.

```sh
python3 docs/disclosure/I-075/verify.py --instrument PNO
```

After implementing the proposed example, test it and reproduce the first case.

```sh
cargo test --locked --offline --manifest-path instruments/piano/physics/Cargo.toml --example i075_pno
cargo run --release --locked --offline --manifest-path instruments/piano/physics/Cargo.toml --example i075_pno -- PNO-01 48000 128 1
```

Keep PNO on the original path while evaluating the candidate. Submit the comparison, worst failure and missing calibration with the experiment. If the checks fail, keep the negative result and drop the example from the candidate build. Revert any later integration separately. Preserve the original probe, its data and the published record.
