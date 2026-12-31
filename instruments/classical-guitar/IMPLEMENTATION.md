# Classical guitar · Flesh release followed by nail release

**CGT · I-075 · Proposed implementation 19/100** · [All assignments](../../docs/disclosure/I-075/) · [Execution contract](../../docs/disclosure/I-075/contract.md) · [Prior work](DESIGN.en.md#prior-work-to-compare)

## Start with the control

Start in [the instrument setup](voice.rs) and [the pluck path](../../shared/voices/src/struck.rs) at `Voice::pluck`. Follow [Voice::raw_sample](../../shared/voices/src/lib.rs) through to the output. In the control, select `BANK` by `code() == "CGT"`, call `start(48000, 57, 0.72)`, render one second, then `release()` and render another second. Use the probe path without the preview fade. The public API exposes audio. Keep proposed internal state in the offline solver.

The [I-059 row](../../docs/disclosure/I-059/results.csv) at that input has peak 0.267012, centroid 342.697182 Hz and PCM SHA-256 `4f3f7a14eb861b3aafc5c3e5e0af8d46a34e9239231cfb0cd73d88464479315a`. This identifies the archived control. Apply the separate gesture below only in the experiment.

[Original plan](DESIGN.md) · [Mechanism and experimental limits](DESIGN.en.md) · [Shared equations](../../docs/disclosure/I-074/protocol.md)

## Build a separate Rust experiment

Create `shared/voices/examples/i075_cgt.rs` in the experiment branch. Use an example-local `State` for the following quantities. Start from rest unless the trial specifies a preparation. First write the limiting-case test below. Then implement the state transition and only then the observer.

**Mechanism.** Give the pad and nail different stiffnesses and track their release positions along the first string. Use the residual pad deflection to set the nail’s initial load.

**State and update order.** Track two finite contact penetrations and separate elastic stores at 0.14L and 0.15L. Resolve the earlier release first and recompute the remaining load on the displaced string. Debit any preload from the finger work budget.

**Limiting-case test.** At zero lag release both in one step independent of iteration order. Removing the second contact removes its impulse and stored energy.

## Run the comparisons

Hold the total finger work constant. Leave the nail alone for 0, 1 and 3 ms, then reverse the order as a control.

| Case | `lag_ms` | `last` |
| --- | --- | --- |
| CGT-01 | 0 | nail |
| CGT-02 | 0 | pad |
| CGT-03 | 1 | nail |
| CGT-04 | 1 | pad |
| CGT-05 | 3 | nail |
| CGT-06 | 3 | pad |

The table specifies primary inputs. For each applicable row also run the paired controls and refinements above. Log **`pad_J`, `nail_J`, `attack_dB`** along with the common energy ledger. Preserve per-port traces before mixing. Record units, event windows and undefined values using the [report format](../../docs/disclosure/I-075/contract.md#results).

**Interpretation.** Measure the first 50 ms fraction in 2–8 kHz and the direction of the initial bridge impulse. Reject a second pulse without corresponding stored or finger energy.

## Review and rollback

Run this now to retrieve the inputs and check the plan from the repository root.

```sh
python3 docs/disclosure/I-075/verify.py --instrument CGT
```

After implementing the proposed example, test it and reproduce the first case.

```sh
cargo test --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_cgt
cargo run --release --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_cgt -- CGT-01 48000 128 1
```

Keep CGT on the original path while evaluating the candidate. Submit the comparison, worst failure and missing calibration with the experiment. If the checks fail, keep the negative result and drop the example from the candidate build. Revert any later integration separately. Preserve the original probe, its data and the published record.
