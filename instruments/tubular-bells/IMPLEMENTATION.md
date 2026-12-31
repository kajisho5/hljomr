# Tubular bells · Strike position and a missing pitch

**TBL · I-075 · Proposed implementation 76/100** · [All assignments](../../docs/disclosure/I-075/) · [Execution contract](../../docs/disclosure/I-075/contract.md) · [Prior work](DESIGN.en.md#prior-work-to-compare)

## Start with the control

Start in [the instrument setup](voice.rs) and [the metal path](../../shared/voices/src/struck.rs) at `Voice::strike`. Follow [Voice::raw_sample](../../shared/voices/src/lib.rs) through to the output. In the control, select `BANK` by `code() == "TBL"`, call `start(48000, 60, 0.72)`, render one second, then `release()` and render another second. Use the probe path without the preview fade. The public API exposes audio. Keep proposed internal state in the offline solver.

The [I-059 row](../../docs/disclosure/I-059/results.csv) at that input has peak 0.339916, centroid 609.491121 Hz and PCM SHA-256 `4f67b9663c5d1a5392f0ce89336c5be9c72a9a10249c1b260e61b943799fd54f`. This identifies the archived control. Apply the separate gesture below only in the experiment.

[Original plan](DESIGN.md) · [Mechanism and experimental limits](DESIGN.en.md) · [Shared equations](../../docs/disclosure/I-074/protocol.md)

## Build a separate Rust experiment

Create `shared/voices/examples/i075_tbl.rs` in the experiment branch. Use an example-local `State` for the following quantities. Start from rest unless the trial specifies a preparation. First write the limiting-case test below. Then implement the state transition and only then the observer.

**Mechanism.** Represent a hanging hollow beam by several bending modes. Weight hammer input by each mode shape and estimate perceived pitch by fitting integer multiples to resolved peaks.

**State and update order.** Store eight elastic beam coordinates. Evaluate strike shape at the specified distance from the top, rank peaks in the first 200 ms, and minimize weighted squared cents errors over possible integer multiples 1…12. Keep the same waveform for both fits.

**Limiting-case test.** The fit selection cannot alter samples. Exact synthetic partials 2,3,4 recover their common fundamental when selecting the largest tied candidate. Flag ambiguous sparse fits.

## Run the comparisons

Strike at 2, 5 and 10% from the top. Compare the first 200 ms with a second fit excluding the lowest peak.

| Case | `position_pct` | `fit` |
| --- | --- | --- |
| TBL-01 | 2 | all |
| TBL-02 | 2 | omit_low |
| TBL-03 | 5 | all |
| TBL-04 | 5 | omit_low |
| TBL-05 | 10 | all |
| TBL-06 | 10 | omit_low |

The table specifies primary inputs. For each applicable row also run the paired controls and refinements above. Log **`lowest_Hz`, `fit_Hz`, `error_cent`** along with the common energy ledger. Preserve per-port traces before mixing. Record units, event windows and undefined values using the [report format](../../docs/disclosure/I-075/contract.md#results).

**Interpretation.** Report fit residual and competing pitch candidates. Reject an inferred fundamental if two candidate fits are indistinguishable within measurement uncertainty.

## Review and rollback

Run this now to retrieve the inputs and check the plan from the repository root.

```sh
python3 docs/disclosure/I-075/verify.py --instrument TBL
```

After implementing the proposed example, test it and reproduce the first case.

```sh
cargo test --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_tbl
cargo run --release --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_tbl -- TBL-01 48000 128 1
```

Keep TBL on the original path while evaluating the candidate. Submit the comparison, worst failure and missing calibration with the experiment. If the checks fail, keep the negative result and drop the example from the candidate build. Revert any later integration separately. Preserve the original probe, its data and the published record.
