# Contrabassoon · Round-trip pressure memory at the lowest note

**CBS · I-075 · Proposed implementation 43/100** · [All assignments](../../docs/disclosure/I-075/) · [Execution contract](../../docs/disclosure/I-075/contract.md) · [Prior work](DESIGN.en.md#prior-work-to-compare)

## Start with the control

Start in [the instrument setup](voice.rs) and [the double-reed path](../../shared/voices/src/pipe.rs) at `Voice::pipe`. Follow [Voice::raw_sample](../../shared/voices/src/lib.rs) through to the output. In the control, select `BANK` by `code() == "CBS"`, call `start(48000, 36, 0.72)`, render one second, then `release()` and render another second. Use the probe path without the preview fade. The public API exposes audio. Keep proposed internal state in the offline solver.

The [I-059 row](../../docs/disclosure/I-059/results.csv) at that input has peak 0.218959, centroid 107.525624 Hz and PCM SHA-256 `c3d0a3cd50ab7c23c75217cd74e1923bf6a97e533615041f90d6139882e988b3`. This identifies the archived control. Apply the separate gesture below only in the experiment.

[Original plan](DESIGN.md) · [Mechanism and experimental limits](DESIGN.en.md) · [Shared equations](../../docs/disclosure/I-074/protocol.md)

## Build a separate Rust experiment

Create `shared/voices/examples/i075_cbs.rs` in the experiment branch. Use an example-local `State` for the following quantities. Start from rest unless the trial specifies a preparation. First write the limiting-case test below. Then implement the state transition and only then the observer.

**Mechanism.** Keep separate losses and delays for successive folds. Store the pressure just before the reed opens and the first return from each bend.

**State and update order.** Keep pressure buffers per fold and an opening-edge counter. Cut supply after ten cycles, advance one measured round trip without clearing delays, then gate on. Use the same event schedule with cleared state for rest mode.

**Limiting-case test.** An empty line has zero pre-opening return. Restart differences vanish when every buffer and reed coordinate is explicitly reset. Count cycles at one fixed probe.

## Run the comparisons

Set opening to 0.75, 1 and 1.25 times nominal. Compare the first ten cycles from rest with a restart one round trip after cutoff.

| Case | `opening_ratio` | `history` |
| --- | --- | --- |
| CBS-01 | 0.75 | rest |
| CBS-02 | 0.75 | restart |
| CBS-03 | 1 | rest |
| CBS-04 | 1 | restart |
| CBS-05 | 1.25 | rest |
| CBS-06 | 1.25 | restart |

The table specifies primary inputs. For each applicable row also run the paired controls and refinements above. Log **`before_Pa`, `echo_ms`, `cycles_count`** along with the common energy ledger. Preserve per-port traces before mixing. Record units, event windows and undefined values using the [report format](../../docs/disclosure/I-075/contract.md#results).

**Interpretation.** Measure period deviations and pressure at reopening. Reject instability that disappears solely by refining fractional delay interpolation.

## Review and rollback

Run this now to retrieve the inputs and check the plan from the repository root.

```sh
python3 docs/disclosure/I-075/verify.py --instrument CBS
```

After implementing the proposed example, test it and reproduce the first case.

```sh
cargo test --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_cbs
cargo run --release --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_cbs -- CBS-01 48000 128 1
```

Keep CBS on the original path while evaluating the candidate. Submit the comparison, worst failure and missing calibration with the experiment. If the checks fail, keep the negative result and drop the example from the candidate build. Revert any later integration separately. Preserve the original probe, its data and the published record.
