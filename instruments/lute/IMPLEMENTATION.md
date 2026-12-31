# Lute · Staggered release of a gut course

**LUT · I-075 · Proposed implementation 26/100** · [All assignments](../../docs/disclosure/I-075/) · [Execution contract](../../docs/disclosure/I-075/contract.md) · [Prior work](DESIGN.en.md#prior-work-to-compare)

## Start with the control

Start in [the instrument setup](voice.rs) and [the pluck path](../../shared/voices/src/struck.rs) at `Voice::pluck`. Follow [Voice::raw_sample](../../shared/voices/src/lib.rs) through to the output. In the control, select `BANK` by `code() == "LUT"`, call `start(48000, 57, 0.72)`, render one second, then `release()` and render another second. Use the probe path without the preview fade. The public API exposes audio. Keep proposed internal state in the offline solver.

The [I-059 row](../../docs/disclosure/I-059/results.csv) at that input has peak 0.246967, centroid 352.074811 Hz and PCM SHA-256 `35345929d704f1632d7b0a09c56ea7d3b5c49a40fe2f54042ae5b8889db78ad8`. This identifies the archived control. Apply the separate gesture below only in the experiment.

[Original plan](DESIGN.md) · [Mechanism and experimental limits](DESIGN.en.md) · [Shared equations](../../docs/disclosure/I-074/protocol.md)

## Build a separate Rust experiment

Create `shared/voices/examples/i075_lut.rs` in the experiment branch. Use an example-local `State` for the following quantities. Start from rest unless the trial specifies a preparation. First write the limiting-case test below. Then implement the state transition and only then the observer.

**Mechanism.** Give each course member independent line density and loss. Store the two finger contact histories and exchange energy only through bridge motion.

**State and update order.** Track separate finger gates, losses and two tensions. Scale second tension by 1+offset/100 and recalculate its travel time and impedance. Shift release timestamps without exchanging physical string constants.

**Limiting-case test.** With the bridge blocked, fitted frequencies are invariant under lag reversal. Equal densities and lengths give the square-root tension ratio.

## Run the comparisons

Cross 0, 0.5 and 1% tension offset with 0 and 4 ms release lag. Exchange the identities of the earlier and later strings.

| Case | `offset_pct` | `lag_ms` |
| --- | --- | --- |
| LUT-01 | 0 | 0 |
| LUT-02 | 0 | 4 |
| LUT-03 | 0.5 | 0 |
| LUT-04 | 0.5 | 4 |
| LUT-05 | 1 | 0 |
| LUT-06 | 1 | 4 |

The table specifies primary inputs. For each applicable row also run the paired controls and refinements above. Log **`first_peak_rel`, `delta_Hz`, `bridge_J`** along with the common energy ledger. Preserve per-port traces before mixing. Record units, event windows and undefined values using the [report format](../../docs/disclosure/I-075/contract.md#results).

**Interpretation.** Measure first 100 ms peak and later beat period. Reject a beat-rate change due to lag alone in the uncoupled linear control.

## Review and rollback

Run this now to retrieve the inputs and check the plan from the repository root.

```sh
python3 docs/disclosure/I-075/verify.py --instrument LUT
```

After implementing the proposed example, test it and reproduce the first case.

```sh
cargo test --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_lut
cargo run --release --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_lut -- LUT-01 48000 128 1
```

Keep LUT on the original path while evaluating the candidate. Submit the comparison, worst failure and missing calibration with the experiment. If the checks fail, keep the negative result and drop the example from the candidate build. Revert any later integration separately. Preserve the original probe, its data and the published record.
