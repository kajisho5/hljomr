# Oboe · Two blades with unequal closing times

**OBO · I-075 · Proposed implementation 35/100** · [All assignments](../../docs/disclosure/I-075/) · [Execution contract](../../docs/disclosure/I-075/contract.md) · [Prior work](DESIGN.en.md#prior-work-to-compare)

## Start with the control

Start in [the instrument setup](voice.rs) and [the double-reed path](../../shared/voices/src/pipe.rs) at `Voice::pipe`. Follow [Voice::raw_sample](../../shared/voices/src/lib.rs) through to the output. In the control, select `BANK` by `code() == "OBO"`, call `start(48000, 69, 0.72)`, render one second, then `release()` and render another second. Use the probe path without the preview fade. The public API exposes audio. Keep proposed internal state in the offline solver.

The [I-059 row](../../docs/disclosure/I-059/results.csv) at that input has peak 0.156959, centroid 724.556119 Hz and PCM SHA-256 `4be9fa8d432dc68687b558d9bf16a692e7725b14537a794573ad1038a1eade13`. This identifies the archived control. Apply the separate gesture below only in the experiment.

[Original plan](DESIGN.md) · [Mechanism and experimental limits](DESIGN.en.md) · [Shared equations](../../docs/disclosure/I-074/protocol.md)

## Build a separate Rust experiment

Create `shared/voices/examples/i075_obo.rs` in the experiment branch. Use an example-local `State` for the following quantities. Start from rest unless the trial specifies a preparation. First write the limiting-case test below. Then implement the state transition and only then the observer.

**Mechanism.** Integrate both blades against the same pressure drop. Clamp their combined aperture at zero and treat tip contact as a separate loss. Keep bending velocities on reopening.

**State and update order.** Advance two blade tips x₁,x₂ oriented into the gap. Set aperture to width times max(g−x₁−x₂,0). Apply equal separating impulses to both tips during compression, keeping loss separate from bore radiation.

**Limiting-case test.** Identical blades with symmetric initial conditions move equally. Zero aperture means zero through-flow. Separating tips cannot receive tensile contact.

## Run the comparisons

Sweep resting gaps 0.2, 0.4 and 0.6 mm with equal blades and a 5% stiffness offset. Compare a single equivalent valve at equal static flow.

| Case | `gap_mm` | `stiffness_ratio` |
| --- | --- | --- |
| OBO-01 | 0.2 | 1 |
| OBO-02 | 0.2 | 1.05 |
| OBO-03 | 0.4 | 1 |
| OBO-04 | 0.4 | 1.05 |
| OBO-05 | 0.6 | 1 |
| OBO-06 | 0.6 | 1.05 |

The table specifies primary inputs. For each applicable row also run the paired controls and refinements above. Log **`gap_min_mm`, `closed_ms`, `tip_J`** along with the common energy ledger. Preserve per-port traces before mixing. Record units, event windows and undefined values using the [report format](../../docs/disclosure/I-075/contract.md#results).

**Interpretation.** Measure closure duration, opening pressure and reopening pressure. Reject airflow through a sealed slit or a difference after swapping symmetric blades.

## Review and rollback

Run this now to retrieve the inputs and check the plan from the repository root.

```sh
python3 docs/disclosure/I-075/verify.py --instrument OBO
```

After implementing the proposed example, test it and reproduce the first case.

```sh
cargo test --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_obo
cargo run --release --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_obo -- OBO-01 48000 128 1
```

Keep OBO on the original path while evaluating the candidate. Submit the comparison, worst failure and missing calibration with the experiment. If the checks fail, keep the negative result and drop the example from the candidate build. Revert any later integration separately. Preserve the original probe, its data and the published record.
