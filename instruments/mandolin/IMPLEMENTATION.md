# Mandolin · Pick direction across a paired course

**MDL · I-075 · Proposed implementation 24/100** · [All assignments](../../docs/disclosure/I-075/) · [Execution contract](../../docs/disclosure/I-075/contract.md) · [Prior work](DESIGN.en.md#prior-work-to-compare)

## Start with the control

Start in [the instrument setup](voice.rs) and [the pluck path](../../shared/voices/src/struck.rs) at `Voice::pluck`. Follow [Voice::raw_sample](../../shared/voices/src/lib.rs) through to the output. In the control, select `BANK` by `code() == "MDL"`, call `start(48000, 62, 0.72)`, render one second, then `release()` and render another second. Use the probe path without the preview fade. The public API exposes audio. Keep proposed internal state in the offline solver.

The [I-059 row](../../docs/disclosure/I-059/results.csv) at that input has peak 0.283751, centroid 771.015687 Hz and PCM SHA-256 `3d8dd999ab78597e9608598a0fe56ca1e229d8b59ab0d43dd58b5535ed37497a`. This identifies the archived control. Apply the separate gesture below only in the experiment.

[Original plan](DESIGN.md) · [Mechanism and experimental limits](DESIGN.en.md) · [Shared equations](../../docs/disclosure/I-074/protocol.md)

## Build a separate Rust experiment

Create `shared/voices/examples/i075_mdl.rs` in the experiment branch. Use an example-local `State` for the following quantities. Start from rest unless the trial specifies a preparation. First write the limiting-case test below. Then implement the state transition and only then the observer.

**Mechanism.** Use separate phases for two strings and a common compliant bridge. Assign the earlier release to the near string, then reverse the pair without retuning.

**State and update order.** Keep two excitation clocks and separate complex mode phases. Use f₂=f₁·2^(split/1200), schedule the second release by elapsed time, then exchange the clocks only. Integrate both bridge powers before mixing.

**Limiting-case test.** For isolated courses compare against abs(f₂−f₁). A 4 s observation with less than one beat is unresolved. Zero split and zero lag are label invariant.

## Run the comparisons

Cross 0, 3 and 6 cents separation with 0 and 2 ms release offsets. Keep identical gains and repeat with a blocked bridge.

| Case | `split_cent` | `lag_ms` |
| --- | --- | --- |
| MDL-01 | 0 | 0 |
| MDL-02 | 0 | 2 |
| MDL-03 | 3 | 0 |
| MDL-04 | 3 | 2 |
| MDL-05 | 6 | 0 |
| MDL-06 | 6 | 2 |

The table specifies primary inputs. For each applicable row also run the paired controls and refinements above. Log **`early_J`, `late_J`, `beat_Hz`** along with the common energy ledger. Preserve per-port traces before mixing. Record units, event windows and undefined values using the [report format](../../docs/disclosure/I-075/contract.md#results).

**Interpretation.** Measure first-attack asymmetry and the four-second beat envelope. Reject a nonzero beat frequency for identical uncoupled strings with equal tuning.

## Review and rollback

Run this now to retrieve the inputs and check the plan from the repository root.

```sh
python3 docs/disclosure/I-075/verify.py --instrument MDL
```

After implementing the proposed example, test it and reproduce the first case.

```sh
cargo test --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_mdl
cargo run --release --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_mdl -- MDL-01 48000 128 1
```

Keep MDL on the original path while evaluating the candidate. Submit the comparison, worst failure and missing calibration with the experiment. If the checks fail, keep the negative result and drop the example from the candidate build. Revert any later integration separately. Preserve the original probe, its data and the published record.
