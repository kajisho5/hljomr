# Flute · Different thresholds on the way up and down

**FLT · I-075 · Proposed implementation 31/100** · [All assignments](../../docs/disclosure/I-075/) · [Execution contract](../../docs/disclosure/I-075/contract.md) · [Prior work](DESIGN.en.md#prior-work-to-compare)

## Start with the control

Start in [the instrument setup](voice.rs) and [the jet path](../../shared/voices/src/pipe.rs) at `Voice::pipe`. Follow [Voice::raw_sample](../../shared/voices/src/lib.rs) through to the output. In the control, select `BANK` by `code() == "FLT"`, call `start(48000, 72, 0.72)`, render one second, then `release()` and render another second. Use the probe path without the preview fade. The public API exposes audio. Keep proposed internal state in the offline solver.

The [I-059 row](../../docs/disclosure/I-059/results.csv) at that input has peak 0.164292, centroid 555.020585 Hz and PCM SHA-256 `4f7aacc8a0f20fd34d1d1a29cf0c359a4df4969a4dc19e2bba6ad25d6ba1dde0`. This identifies the archived control. Apply the separate gesture below only in the experiment.

[Original plan](DESIGN.md) · [Mechanism and experimental limits](DESIGN.en.md) · [Shared equations](../../docs/disclosure/I-074/protocol.md)

## Build a separate Rust experiment

Create `shared/voices/examples/i075_flt.rs` in the experiment branch. Use an example-local `State` for the following quantities. Start from rest unless the trial specifies a preparation. First write the limiting-case test below. Then implement the state transition and only then the observer.

**Mechanism.** Convect a small transverse perturbation across the embouchure and split flow at the edge using the delayed displacement. Retain the current bore modes across the sweep reversal.

**State and update order.** Track fractional convection delay, edge displacement and register index. Use convection speed 0.4 times jet speed, read displacement at the exit and map through tanh(displacement/halfwidth). Keep bore history at 45 m/s and classify sustained periods on both branches.

**Limiting-case test.** At 10 m/s the three delays are 2, 2.5 and 3 ms. Missing transitions remain unclassified. A ramp reversal alone cannot clear pipe energy.

## Run the comparisons

Cross 8, 10 and 12 mm paths with a 10–45–10 m/s jet ramp over 4 s. Repeat at half sweep speed and with imposed oscillator pitch disabled.

| Case | `path_mm` | `cycle_s` |
| --- | --- | --- |
| FLT-01 | 8 | 4 |
| FLT-02 | 8 | 8 |
| FLT-03 | 10 | 4 |
| FLT-04 | 10 | 8 |
| FLT-05 | 12 | 4 |
| FLT-06 | 12 | 8 |

The table specifies primary inputs. For each applicable row also run the paired controls and refinements above. Log **`delay_us`, `up_mps`, `down_mps`** along with the common energy ledger. Preserve per-port traces before mixing. Record units, event windows and undefined values using the [report format](../../docs/disclosure/I-075/contract.md#results).

**Interpretation.** Measure transition and return speeds for the second register. Reject a claimed hysteresis loop that collapses as sweep speed approaches zero.

## Review and rollback

Run this now to retrieve the inputs and check the plan from the repository root.

```sh
python3 docs/disclosure/I-075/verify.py --instrument FLT
```

After implementing the proposed example, test it and reproduce the first case.

```sh
cargo test --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_flt
cargo run --release --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_flt -- FLT-01 48000 128 1
```

Keep FLT on the original path while evaluating the candidate. Submit the comparison, worst failure and missing calibration with the experiment. If the checks fail, keep the negative result and drop the example from the candidate build. Revert any later integration separately. Preserve the original probe, its data and the published record.
