# E-flat clarinet · Reed stiffness on a shortened cylindrical bore

**ECL · I-075 · Proposed implementation 39/100** · [All assignments](../../docs/disclosure/I-075/) · [Execution contract](../../docs/disclosure/I-075/contract.md) · [Prior work](DESIGN.en.md#prior-work-to-compare)

## Start with the control

Start in [the instrument setup](voice.rs) and [the cylindrical-reed path](../../shared/voices/src/pipe.rs) at `Voice::pipe`. Follow [Voice::raw_sample](../../shared/voices/src/lib.rs) through to the output. In the control, select `BANK` by `code() == "ECL"`, call `start(48000, 74, 0.72)`, render one second, then `release()` and render another second. Use the probe path without the preview fade. The public API exposes audio. Keep proposed internal state in the offline solver.

The [I-059 row](../../docs/disclosure/I-059/results.csv) at that input has peak 0.137419, centroid 751.002675 Hz and PCM SHA-256 `db44f7a08b950be80cd35cafb7bd39684891aa35e63b06570fe8e258309a8fd9`. This identifies the archived control. Apply the separate gesture below only in the experiment.

[Original plan](DESIGN.md) · [Mechanism and experimental limits](DESIGN.en.md) · [Shared equations](../../docs/disclosure/I-074/protocol.md)

## Build a separate Rust experiment

Create `shared/voices/examples/i075_ecl.rs` in the experiment branch. Use an example-local `State` for the following quantities. Start from rest unless the trial specifies a preparation. First write the limiting-case test below. Then implement the state transition and only then the observer.

**Mechanism.** Keep the rest opening constant as reed stiffness changes. Compute the phase of the reed relative to the pressure at the first open hole.

**State and update order.** Carry reed displacement, velocity and hole pressure. Scale bending stiffness at fixed rest slit and mass. Calibrate static flow separately, then accumulate complex demodulation of tip motion and hole pressure over 20 cycles at the tracked frequency.

**Limiting-case test.** A decoupled reed frequency follows sqrt(stiffness ratio). Delay a synthetic sinusoid a quarter period and recover −π/2 under the recorded phase convention.

## Run the comparisons

Use stiffness factors 0.8, 1 and 1.2. Match static flow and compare with a longer clarinet adjusted to the same first resonance.

| Case | `stiffness_ratio` | `length` |
| --- | --- | --- |
| ECL-01 | 0.8 | short |
| ECL-02 | 0.8 | long |
| ECL-03 | 1 | short |
| ECL-04 | 1 | long |
| ECL-05 | 1.2 | short |
| ECL-06 | 1.2 | long |

The table specifies primary inputs. For each applicable row also run the paired controls and refinements above. Log **`flow_m3s`, `phase_rad`, `tip_Hz`** along with the common energy ledger. Preserve per-port traces before mixing. Record units, event windows and undefined values using the [report format](../../docs/disclosure/I-075/contract.md#results).

**Interpretation.** Measure the least pressure sustaining the upper register for 100 ms. Reject a threshold set solely by a fixed pressure switch.

## Review and rollback

Run this now to retrieve the inputs and check the plan from the repository root.

```sh
python3 docs/disclosure/I-075/verify.py --instrument ECL
```

After implementing the proposed example, test it and reproduce the first case.

```sh
cargo test --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_ecl
cargo run --release --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_ecl -- ECL-01 48000 128 1
```

Keep ECL on the original path while evaluating the candidate. Submit the comparison, worst failure and missing calibration with the experiment. If the checks fail, keep the negative result and drop the example from the candidate build. Revert any later integration separately. Preserve the original probe, its data and the published record.
