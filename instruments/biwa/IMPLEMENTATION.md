# Biwa · Pitch change during a broad plectrum stroke

**BWA · I-075 · Proposed implementation 97/100** · [All assignments](../../docs/disclosure/I-075/) · [Execution contract](../../docs/disclosure/I-075/contract.md) · [Prior work](DESIGN.en.md#prior-work-to-compare)

## Start with the control

Start in [the instrument setup](voice.rs) and [the pluck path](../../shared/voices/src/struck.rs) at `Voice::pluck`. Follow [Voice::raw_sample](../../shared/voices/src/lib.rs) through to the output. In the control, select `BANK` by `code() == "BWA"`, call `start(48000, 48, 0.72)`, render one second, then `release()` and render another second. Use the probe path without the preview fade. The public API exposes audio. Keep proposed internal state in the offline solver.

The [I-059 row](../../docs/disclosure/I-059/results.csv) at that input has peak 0.296387, centroid 341.114160 Hz and PCM SHA-256 `f65e1913cd9ad7367d30e75ef3ff9d9965ad31ec0cb5428825be6b1f0625ef3e`. This identifies the archived control. Apply the separate gesture below only in the experiment.

[Original plan](DESIGN.md) · [Mechanism and experimental limits](DESIGN.en.md) · [Shared equations](../../docs/disclosure/I-074/protocol.md)

## Build a separate Rust experiment

Create `shared/voices/examples/i075_bwa.rs` in the experiment branch. Use an example-local `State` for the following quantities. Start from rest unless the trial specifies a preparation. First write the limiting-case test below. Then implement the state transition and only then the observer.

**Mechanism.** Represent the high fret and stopped string by two inclined segments. Sum their changes of length to update tension. Integrate contact over the finite bachi width.

**State and update order.** Store lengths on both sides of the high fret. Compute extension as the sum of hypot(span,depth)−span. Update tension by axial stiffness times total extension. Integrate the stroke over the width using normalized quadrature weights.

**Limiting-case test.** No extra tension at zero depth. In the frozen-tension pair width can alter input weights but cannot retune the unloaded string. Verify unchanged total force on a flat test patch.

## Run the comparisons

Use stop depths 0, 2 and 4 mm at fixed strike velocity. Cross two bachi widths and repeat with tension held constant.

| Case | `stop_mm` | `width_mm` |
| --- | --- | --- |
| BWA-01 | 0 | 5 |
| BWA-02 | 0 | 15 |
| BWA-03 | 2 | 5 |
| BWA-04 | 2 | 15 |
| BWA-05 | 4 | 5 |
| BWA-06 | 4 | 15 |

The table specifies primary inputs. For each applicable row also run the paired controls and refinements above. Log **`extension_mm`, `tension_N`, `attack_dB`** along with the common energy ledger. Preserve per-port traces before mixing. Record units, event windows and undefined values using the [report format](../../docs/disclosure/I-075/contract.md#results).

**Interpretation.** Measure last release time and first 100 ms pitch. Reject a depth-dependent tension shift in the frozen-tension control at fixed speaking length.

## Review and rollback

Run this now to retrieve the inputs and check the plan from the repository root.

```sh
python3 docs/disclosure/I-075/verify.py --instrument BWA
```

After implementing the proposed example, test it and reproduce the first case.

```sh
cargo test --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_bwa
cargo run --release --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_bwa -- BWA-01 48000 128 1
```

Keep BWA on the original path while evaluating the candidate. Submit the comparison, worst failure and missing calibration with the experiment. If the checks fail, keep the negative result and drop the example from the candidate build. Revert any later integration separately. Preserve the original probe, its data and the published record.
