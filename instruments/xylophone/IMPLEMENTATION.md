# Xylophone · Undercut shape at constant first pitch

**XYL · I-075 · Proposed implementation 73/100** · [All assignments](../../docs/disclosure/I-075/) · [Execution contract](../../docs/disclosure/I-075/contract.md) · [Prior work](DESIGN.en.md#prior-work-to-compare)

## Start with the control

Start in [the instrument setup](voice.rs) and [the wood path](../../shared/voices/src/struck.rs) at `Voice::strike`. Follow [Voice::raw_sample](../../shared/voices/src/lib.rs) through to the output. In the control, select `BANK` by `code() == "XYL"`, call `start(48000, 72, 0.72)`, render one second, then `release()` and render another second. Use the probe path without the preview fade. The public API exposes audio. Keep proposed internal state in the offline solver.

The [I-059 row](../../docs/disclosure/I-059/results.csv) at that input has peak 0.338385, centroid 797.352326 Hz and PCM SHA-256 `2ce9198f0e576e8f826c9c05f300d38fb4381cedbeb8f5218368078455312f1e`. This identifies the archived control. Apply the separate gesture below only in the experiment.

[Original plan](DESIGN.md) · [Mechanism and experimental limits](DESIGN.en.md) · [Shared equations](../../docs/disclosure/I-074/protocol.md)

## Build a separate Rust experiment

Create `shared/voices/examples/i075_xyl.rs` in the experiment branch. Use an example-local `State` for the following quantities. Start from rest unless the trial specifies a preparation. First write the limiting-case test below. Then implement the state transition and only then the observer.

**Mechanism.** Divide a free bar into 32 sections. For local thickness h use mass per length proportional to h and bending rigidity proportional to h³. Remove rigid translations and rotations before modal fitting.

**State and update order.** Build a symmetric central undercut over the middle half of the bar. Use constant width, density and E, assembling beam masses and EI per cell. Project out the two rigid bending coordinates. Bracket length to recover the original first elastic peak.

**Limiting-case test.** The uniform bar recovers its starting length and the free-free beam ratio f₂/f₁ near 2.7565. A half-thickness cell has one eighth the local bending rigidity.

## Run the comparisons

Use central thicknesses 100, 80 and 60%. Rescale length to restore first pitch, then repeat with 64 sections.

| Case | `thickness_pct` | `sections` |
| --- | --- | --- |
| XYL-01 | 100 | 32 |
| XYL-02 | 100 | 64 |
| XYL-03 | 80 | 32 |
| XYL-04 | 80 | 64 |
| XYL-05 | 60 | 32 |
| XYL-06 | 60 | 64 |

The table specifies primary inputs. For each applicable row also run the paired controls and refinements above. Log **`length_mm`, `peak2_ratio`, `peak3_ratio`** along with the common energy ledger. Preserve per-port traces before mixing. Record units, event windows and undefined values using the [report format](../../docs/disclosure/I-075/contract.md#results).

**Interpretation.** Measure second and third bending frequency ratios. Reject an alleged undercut effect that disappears under refinement or changes only the first frequency.

## Review and rollback

Run this now to retrieve the inputs and check the plan from the repository root.

```sh
python3 docs/disclosure/I-075/verify.py --instrument XYL
```

After implementing the proposed example, test it and reproduce the first case.

```sh
cargo test --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_xyl
cargo run --release --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_xyl -- XYL-01 48000 128 1
```

Keep XYL on the original path while evaluating the candidate. Submit the comparison, worst failure and missing calibration with the experiment. If the checks fail, keep the negative result and drop the example from the candidate build. Revert any later integration separately. Preserve the original probe, its data and the published record.
