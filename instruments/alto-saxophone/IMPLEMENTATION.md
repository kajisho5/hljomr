# Alto saxophone · Lip compression versus reed restraint

**ASX · I-075 · Proposed implementation 45/100** · [All assignments](../../docs/disclosure/I-075/) · [Execution contract](../../docs/disclosure/I-075/contract.md) · [Prior work](DESIGN.en.md#prior-work-to-compare)

## Start with the control

Start in [the instrument setup](voice.rs) and [the single-reed path](../../shared/voices/src/pipe.rs) at `Voice::pipe`. Follow [Voice::raw_sample](../../shared/voices/src/lib.rs) through to the output. In the control, select `BANK` by `code() == "ASX"`, call `start(48000, 63, 0.72)`, render one second, then `release()` and render another second. Use the probe path without the preview fade. The public API exposes audio. Keep proposed internal state in the offline solver.

The [I-059 row](../../docs/disclosure/I-059/results.csv) at that input has peak 0.146879, centroid 368.038455 Hz and PCM SHA-256 `237ffd628b65b30cf8537dc9d2bd85863c9db9533488df61f154f57ea0fc7d54`. This identifies the archived control. Apply the separate gesture below only in the experiment.

[Original plan](DESIGN.md) · [Mechanism and experimental limits](DESIGN.en.md) · [Shared equations](../../docs/disclosure/I-074/protocol.md)

## Build a separate Rust experiment

Create `shared/voices/examples/i075_asx.rs` in the experiment branch. Use an example-local `State` for the following quantities. Start from rest unless the trial specifies a preparation. First write the limiting-case test below. Then implement the state transition and only then the observer.

**Mechanism.** Let lower-lip pressure narrow the static slit and contact length shorten the free blade. Compute stiffness from the active length while keeping oral pressure independent.

**State and update order.** Keep blade deflection and lip contact length separately. For a trial free length fraction 0.9, 1 or 1.1 respectively, use k/k₀=(L₀/L)³. Hold rest aperture at the commanded gap when testing the constant-stiffness variant.

**Limiting-case test.** At unity gap the two stiffness variants agree. With no pressure and zero initial motion the equilibrium slit equals the command.

## Run the comparisons

Cross gap factors 0.7, 1 and 1.3 with three pressure levels. Repeat with unchanged stiffness, then at equal pitch with the tenor model.

| Case | `gap_ratio` | `pressure_Pa` |
| --- | --- | --- |
| ASX-01 | 0.7 | 500 |
| ASX-02 | 0.7 | 1000 |
| ASX-03 | 0.7 | 1500 |
| ASX-04 | 1 | 500 |
| ASX-05 | 1 | 1000 |
| ASX-06 | 1 | 1500 |
| ASX-07 | 1.3 | 500 |
| ASX-08 | 1.3 | 1000 |
| ASX-09 | 1.3 | 1500 |

The table specifies primary inputs. For each applicable row also run the paired controls and refinements above. Log **`free_mm`, `k_Npm`, `open_pct`** along with the common energy ledger. Preserve per-port traces before mixing. Record units, event windows and undefined values using the [report format](../../docs/disclosure/I-075/contract.md#results).

**Interpretation.** Measure pitch and summed partials 2–8 relative to the fundamental. Reject a lip-load explanation if the reed state never changes.

## Review and rollback

Run this now to retrieve the inputs and check the plan from the repository root.

```sh
python3 docs/disclosure/I-075/verify.py --instrument ASX
```

After implementing the proposed example, test it and reproduce the first case.

```sh
cargo test --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_asx
cargo run --release --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_asx -- ASX-01 48000 128 1
```

Keep ASX on the original path while evaluating the candidate. Submit the comparison, worst failure and missing calibration with the experiment. If the checks fail, keep the negative result and drop the example from the candidate build. Revert any later integration separately. Preserve the original probe, its data and the published record.
