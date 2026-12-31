# Piccolo trumpet · Register selection on a short trumpet

**PTP · I-075 · Proposed implementation 49/100** · [All assignments](../../docs/disclosure/I-075/) · [Execution contract](../../docs/disclosure/I-075/contract.md) · [Prior work](DESIGN.en.md#prior-work-to-compare)

## Start with the control

Start in [the instrument setup](voice.rs) and [the lip path](../../shared/voices/src/pipe.rs) at `Voice::pipe`. Follow [Voice::raw_sample](../../shared/voices/src/lib.rs) through to the output. In the control, select `BANK` by `code() == "PTP"`, call `start(48000, 79, 0.72)`, render one second, then `release()` and render another second. Use the probe path without the preview fade. The public API exposes audio. Keep proposed internal state in the offline solver.

The [I-059 row](../../docs/disclosure/I-059/results.csv) at that input has peak 0.134407, centroid 1367.278842 Hz and PCM SHA-256 `6e6abbd11d016976615df9b1092c84d5e4f689a16b20e43f7ac75906c1d507c9`. This identifies the archived control. Apply the separate gesture below only in the experiment.

[Original plan](DESIGN.md) · [Mechanism and experimental limits](DESIGN.en.md) · [Shared equations](../../docs/disclosure/I-074/protocol.md)

## Build a separate Rust experiment

Create `shared/voices/examples/i075_ptp.rs` in the experiment branch. Use an example-local `State` for the following quantities. Start from rest unless the trial specifies a preparation. First write the limiting-case test below. Then implement the state transition and only then the observer.

**Mechanism.** Keep lip mass fixed as a short tube replaces the normal length. Sweep lip stiffness through the adjacent inlet resonances while preserving lip velocity.

**State and update order.** Measure two adjacent peaks with a small pulse. Track lip q,v and set stiffness to m(2πf)² following a two-second sweep each way. Replace only the drive by a matched sine for the control and keep bore state at turnaround.

**Limiting-case test.** Zero pressure and rest give no free oscillation. The uncoupled lip follows the stiffness law. Record missing transitions separately from a zero hysteresis width.

## Run the comparisons

Traverse two adjacent resonances in 2 s in each direction. Compare a pressure-driven lip with a prescribed sine and a long tube at matched sounding pitch.

| Case | `tube` | `lip` |
| --- | --- | --- |
| PTP-01 | short | free |
| PTP-02 | short | prescribed |
| PTP-03 | long | free |
| PTP-04 | long | prescribed |

The table specifies primary inputs. For each applicable row also run the paired controls and refinements above. Log **`up_Hz`, `down_Hz`, `lip_J`** along with the common energy ledger. Preserve per-port traces before mixing. Record units, event windows and undefined values using the [report format](../../docs/disclosure/I-075/contract.md#results).

**Interpretation.** Track lip eigenfrequency at each transition and time locked to each bore peak. Reject a switch hard-coded to the MIDI key.

## Review and rollback

Run this now to retrieve the inputs and check the plan from the repository root.

```sh
python3 docs/disclosure/I-075/verify.py --instrument PTP
```

After implementing the proposed example, test it and reproduce the first case.

```sh
cargo test --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_ptp
cargo run --release --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_ptp -- PTP-01 48000 128 1
```

Keep PTP on the original path while evaluating the candidate. Submit the comparison, worst failure and missing calibration with the experiment. If the checks fail, keep the negative result and drop the example from the candidate build. Revert any later integration separately. Preserve the original probe, its data and the published record.
